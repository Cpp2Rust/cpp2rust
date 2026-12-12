// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/converter.h"

#include <clang/AST/APValue.h>
#include <clang/AST/IgnoreExpr.h>
#include <clang/AST/ParentMapContext.h>
#include <clang/Basic/LangOptions.h>
#include <clang/Basic/SourceManager.h>
#include <clang/Basic/Version.h>
#include <clang/Sema/Template.h>
#include <llvm/ADT/DenseMap.h>
#include <llvm/ADT/StringExtras.h>
#include <llvm/Support/ConvertUTF.h>
#include <llvm/Support/ErrorHandling.h>

#include <algorithm>
#include <format>
#include <map>
#include <ranges>
#include <utility>

#include "compiler.h"
#include "converter/converter_lib.h"
#include "converter/lex.h"
#include "converter/mapper.h"
#include "converter/models/boxed_vars.h"
#include "converter/printer.h"
#include "converter/rules/decls.h"
#include "converter/rules/registry.h"

namespace cpp2rust {
std::unordered_map<std::string, std::string> Converter::inner_structs_;
std::unordered_set<std::string> Converter::decl_ids_;
std::unordered_set<std::string> Converter::globals_;
std::vector<std::string> Converter::global_inits_;
Converter::RecordIndex Converter::record_decls_;
std::map<std::string, Converter::DeferredBlock> Converter::deferred_impls_;
std::map<std::string, std::map<std::string, const RecordTrait *>>
    Converter::declared_record_traits_;
std::set<std::pair<std::string, std::string>>
    Converter::converted_record_traits_;

void Converter::EmitFilePreamble() {
  // The body of an unsafe fn is an unsafe context, as in Rust 2021.
  StrCat(R"(#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Write, Seek};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
)");
}

void Converter::EmitDeferredBlock(const DeferredBlock &block,
                                  std::string &out) {
  out += block.header;
  out += " {\n";
  out += block.body;
  out += "}\n";
}

void Converter::EmitDeferredImpls(std::string &out) {
  for (const auto &[header, impl] : deferred_impls_) {
    EmitDeferredBlock(impl, out);
  }
}

Converter::DeferredBlock &Converter::DeferredImpl(std::string header) {
  auto [it, inserted] = deferred_impls_.try_emplace(header);
  if (inserted) {
    it->second.header = std::move(header);
  }
  return it->second;
}

void Converter::EmitUndefinedRecordTraits(Model model, std::string &out) {
  bool is_unsafe = model == Model::kUnsafe;
  for (const auto &[record, traits] : declared_record_traits_) {
    for (const auto &[name, trait] : traits) {
      if (converted_record_traits_.contains({record, name})) {
        continue;
      }
      const auto &spelling = is_unsafe ? trait->unsafe : trait->refcount;
      out += std::format(
          "impl {} for {} {{ {} {{ unreachable!(\"{}::{} is never defined\") "
          "}} }}\n",
          spelling.constructor ? spelling.constructor : trait->name, record,
          spelling.signature, record, trait->method);
    }
  }
}

void Converter::DeclareRecordTraits(const clang::CXXRecordDecl *decl) {
  auto &traits = declared_record_traits_[GetRecordName(decl)];
  for (auto *method : decl->methods()) {
    if (auto *trait = GetRecordTrait(method);
        trait && !IsDerivedCopyOrMove(method)) {
      traits.emplace(trait->name, trait);
    }
  }
  if (traits.contains(kCopyConstructible.name) &&
      !decl->hasUserDeclaredMoveConstructor()) {
    traits.emplace(kMoveConstructible.name, &kMoveConstructible);
  }
  if (traits.contains(kCopyAssignable.name) &&
      !decl->hasUserDeclaredMoveAssignment()) {
    traits.emplace(kMoveAssignable.name, &kMoveAssignable);
  }
}

std::string Converter::ForceGlobalInit(const clang::VarDecl *decl) {
  return std::format("std::cell::LazyCell::force(&*&raw const {});",
                     GetNamedDeclAsString(decl));
}

void Converter::EmitGlobalInits(Model model, std::string &out) {
  out += model == Model::kUnsafe ? "pub unsafe fn __cpp2rust_init_globals() {\n"
                                 : "pub fn __cpp2rust_init_globals() {\n";
  for (const auto &line : global_inits_) {
    out += line;
    out += '\n';
  }
  out += "}\n";
}

void Converter::EmitOpaqueRecords(Model model, std::string &out) {
  record_decls_.ForEachUndefined([&](const std::string &name) {
    if (model == Model::kRefCount) {
      out += "#[derive(Clone, Copy, Default, ByteRepr, VaArg, FnPtrArg, "
             "ZeroInitialization, Destructible, TriviallyDestructible)]";
      out += "#[byte_size(1)]";
    } else {
      out += "#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, "
             "TriviallyDestructible)]";
    }
    out += "pub struct ";
    out += name;
    out += ";\n";
  });
}

bool Converter::VisitRecoveryExpr(clang::RecoveryExpr *expr) {
  llvm::errs() << "RecoveryExpr: ";
  expr->dump();
  exit(1);
  return false;
}

bool Converter::Convert(clang::QualType qual_type) {
  // Catch va_list before desugaring
  if (IsVaListType(qual_type)) {
    StrCat("*const VaArg");
    return false;
  }

  if (auto decl = qual_type->getAsRecordDecl();
      decl && IsUserDefinedDecl(decl)) {
    record_decls_.MarkReferenced(GetRecordName(decl));
  }

  auto mapped = Mapper::Map(*this, qual_type);
  if (!mapped.empty() && mapped != token::kIgnoreRule) {
    StrCat(mapped);
    return false;
  }

  qual_type = qual_type.getUnqualifiedType().getDesugaredType(ctx_);
  return TraverseType(qual_type);
}

std::string Converter::GetUnboxedTypeAsString(clang::QualType qual_type) {
  return ToString(qual_type);
}

std::string Converter::GetUnboxedDefaultAsString(clang::QualType qual_type) {
  return GetDefaultAsString(qual_type);
}

std::string
Converter::GetTemplateArgumentAsString(const clang::TemplateArgument &arg) {
  switch (arg.getKind()) {
  case clang::TemplateArgument::Type:
    if (IsReferenceToObject(arg.getAsType())) {
      return GetReferenceMarkerAsString(arg.getAsType());
    }
    return GetUnboxedTypeAsString(arg.getAsType());
  case clang::TemplateArgument::Integral:
    if (!arg.getIntegralType()->isBooleanType()) {
      llvm::SmallString<16> value;
      arg.getAsIntegral().toString(value);
      return std::string(value);
    }
    [[fallthrough]];
  case clang::TemplateArgument::NullPtr:
  case clang::TemplateArgument::Declaration:
  case clang::TemplateArgument::StructuralValue: {
    auto expr = GetSema().BuildExpressionFromNonTypeTemplateArgument(
        arg, clang::SourceLocation());
    assert(expr.isUsable() && "cannot build non-type template argument");
    Buffer buf(*this);
    Convert(expr.get());
    return std::move(buf).str();
  }
  default:
    assert(0 && "template parameter is not bound to a type or a value");
    return {};
  }
}

std::string Converter::ConvertPointeeType(clang::QualType ptr_type) {
  assert(!ptr_type.isNull() && ptr_type->isPointerType());
  auto pointee = ptr_type->getPointeeType();
  if (!pointee->isRecordType()) {
    return std::string(Trim(ToString(pointee)));
  }

  auto str = ToString(ptr_type);
  Unwrap(str, "*mut ", "");
  Unwrap(str, "*const ", "");
  return std::string(Trim(str));
}

bool Converter::VisitBuiltinType(clang::BuiltinType *type) {
  auto mapped = Mapper::Map(*this, clang::QualType(type, 0));
  if (mapped.empty()) {
    llvm::report_fatal_error(llvm::Twine("no type rule for builtin type: ") +
                             type->getName(ctx_.getPrintingPolicy()));
  }
  StrCat(mapped);
  return false;
}

bool Converter::VisitRecordType(clang::RecordType *type) {
  auto *decl = type->getDecl();
  if (auto lambda = AsLambdaClass(clang::QualType(type, 0))) {
    if (lambda->isGenericLambda()) {
      StrCat("FnPtr<Generic>");
      return false;
    }
    auto proto = lambda->getLambdaCallOperator()
                     ->getType()
                     ->castAs<clang::FunctionProtoType>();
    StrCat(std::format("FnPtr<{}>", ConvertFunctionPointerType(proto)));
    return false;
  }

  StrCat(GetRecordName(decl));
  return false;
}

bool Converter::VisitEnumType(clang::EnumType *type) {
  StrCat(GetRecordName(type->getDecl()));
  return false;
}

std::string
Converter::ConvertPointer(clang::Expr *expr,
                          std::optional<clang::QualType> implicit_convert_to,
                          int line) {
  log() << "ConvertPointer called from line " << line << '\n';
  PushExprKind push(*this, ExprKind::AddrOf);
  return ToString(expr, implicit_convert_to);
}

std::string Converter::ConvertFreshPointer(
    clang::Expr *expr, std::optional<clang::QualType> implicit_convert_to) {
  auto str = ConvertPointer(expr, implicit_convert_to);
  MarkFresh();
  return str;
}

std::string Converter::MakeFresh(std::string str) {
  if (isFresh()) {
    return str;
  }
  MarkFresh();
  return std::format("({}).clone()", std::move(str));
}

std::string Converter::ConvertFreshObject(clang::Expr *expr) {
  return ConvertFreshPointer(expr);
}

std::string Converter::ConvertPointerReceiver(
    clang::Expr *arg, std::string_view param_type,
    std::optional<clang::QualType> implicit_convert_to) {
  auto ptr = clang::isa<clang::MaterializeTemporaryExpr>(arg->IgnoreImpCasts())
                 ? CreateTemporary(
                       arg, ctx_.getLValueReferenceType(
                                implicit_convert_to.value_or(arg->getType())))
                       .Expression()
                 : ConvertFreshObject(arg);
  if (param_type.empty()) {
    return ptr;
  }
  return std::format("({} as {})", ptr, param_type);
}

std::string Converter::ConvertElementPtr(clang::Expr *arg) {
  auto elem = ctx_.getAsArrayType(arg->getType())->getElementType();
  return std::format("({} as {})", ConvertFreshPointer(arg),
                     ToStringBase(ctx_.getPointerType(elem)));
}

Converter::Temporary Converter::CreateTemporary(clang::Expr *init,
                                                clang::QualType bound_type) {
  bool extended = IsExtendedTemporary(init->IgnoreImpCasts());
  auto *declarations =
      extended ? materialized_temp_bindings_ : full_expression_temporaries_;
  assert(declarations && "temporary outside the scope of its lifetime");
  auto type = bound_type.getNonReferenceType();
  bool outer_borrows = std::exchange(borrows_, false);
  std::optional<std::string> inline_value;
  if (inline_temporaries_ && !extended && !type.isDestructedType() &&
      !GetTemporaryPlacementInitializer(ctx_, init, type)) {
    inline_value = TemporaryValue(init, bound_type);
    if (!isRead()) {
      Temporary temporary;
      temporary.ref =
          TemporaryPointer(std::format("({})", *inline_value), type, false);
      temporary.expression = temporary.ref;
      borrows_ = outer_borrows;
      return temporary;
    }
  }
  bool is_static = extended && in_const_initializer_;
  Temporary temporary{.name = NewTempName()};
  const auto &name = temporary.name;
  if (auto *placement = GetTemporaryPlacementInitializer(ctx_, init, type);
      placement && !is_static) {
    Buffer buf(*this);
    ConvertIntoStorage(const_cast<clang::Expr *>(placement),
                       GetPlacementReceiver(name));
    *declarations +=
        std::format("temporary!({}: {} = {});", name,
                    llvm::StringRef(PlacementStorageType(type)).trim().str(),
                    PlacementStorageValue(type));
    temporary.binding =
        std::format("temporary!({}, {})", name, std::move(buf).str());
  } else {
    auto storage_type = TemporaryType(type);
    auto value = inline_value ? std::move(*inline_value)
                              : TemporaryValue(init, bound_type);
    std::string static_mut = *keyword_mut_ ? "mut " : "";
    if (is_static && type.isDestructedType()) {
      value = std::format("{{ let __static: {} = {}; "
                          "libcc2rs::register_static_destructor(|| {}); "
                          "__static }}",
                          storage_type, value, StaticDestructorCall(name));
    }
    if (is_static && LazyStaticInit()) {
      *declarations += std::format(
          "static mut {} : {}{}> = {} unsafe {{ {} }});", name,
          token::kLazyCellType, storage_type, token::kLazyCellNew, value);
      temporary.ref = std::format(
          "std::cell::LazyCell::force_mut(&mut *&raw mut {})", name);
      borrows_ = outer_borrows;
      return temporary;
    }
    if (is_static) {
      *declarations += std::format("static {}{} : {} = {};", static_mut, name,
                                   storage_type, value);
    } else {
      *declarations += std::format("temporary!({}: {} = {});", name,
                                   llvm::StringRef(storage_type).trim().str(),
                                   PlacementStorageValue(type));
      temporary.binding = std::format("temporary!({} = {})", name, value);
    }
  }
  temporary.ref = TemporaryPointer(name, type, is_static);
  if (!is_static) {
    temporary.expression = TemporaryReferencePointer(temporary.binding, type);
    temporary.binding += ';';
  }
  borrows_ = outer_borrows;
  return temporary;
}

std::string Converter::TemporaryType(clang::QualType type) {
  return ToStringBase(type);
}

std::string Converter::TemporaryValue(clang::Expr *init,
                                      clang::QualType bound_type) {
  auto type = bound_type.getNonReferenceType();
  ScopedPush init_type(curr_init_type_, type);
  return ConvertFreshRValue(init, type);
}

std::string Converter::TemporaryPointer(std::string_view name, clang::QualType,
                                        bool is_static) {
  return is_static ? std::format("& mut *& raw mut {}", name)
                   : std::format("& mut {}", name);
}

std::string Converter::TemporaryReferencePointer(std::string pointer,
                                                 clang::QualType) {
  return pointer;
}

std::string Converter::ConvertLValue(clang::Expr *expr) {
  PushExprKind push(*this, ExprKind::LValue);
  return ToString(expr);
}

std::string
Converter::ConvertRValue(clang::Expr *expr,
                         std::optional<clang::QualType> implicit_convert_to,
                         int line) {
  log() << "ConvertRValue called from line " << line << '\n';
  PushExprKind push(*this, ExprKind::RValue);
  return ToString(expr, implicit_convert_to);
}

std::string Converter::ConvertFreshRValue(
    clang::Expr *expr, std::optional<clang::QualType> implicit_convert_to) {
  std::string str;
  {
    PushExprKind push(*this, ExprKind::FreshRValue);
    str = ToString(expr, implicit_convert_to);
  }
  if (expr->getType()->isVoidType()) {
    MarkFresh();
    return str;
  }
  if (expr->getType()->isPointerType()) {
    if (!isFresh()) {
      MarkRead();
    }
    return str;
  }
  return MakeFresh(std::move(str));
}

bool Converter::VisitConstantArrayType(clang::ConstantArrayType *type) {
  StrCat('[');
  Convert(type->getElementType());
  auto size = GetNumAsString(type->getSize());
  StrCat(std::format("; {}]", size.c_str()));
  return false;
}

bool Converter::VisitIncompleteArrayType(clang::IncompleteArrayType *type) {
  StrCat('[');
  Convert(type->getElementType());
  StrCat("; 0]");
  return false;
}

bool Converter::VisitReferenceType(clang::ReferenceType *type) {
  auto pointee_type = type->getPointeeType();
  if (pointee_type->isFunctionType()) {
    return Convert(ctx_.getPointerType(pointee_type));
  }
  StrCat(pointee_type.isConstQualified() ? "*const" : "*mut");
  return Convert(pointee_type);
}

std::string
Converter::ConvertFunctionPointerType(const clang::FunctionProtoType *proto) {
  std::string result = "fn(";
  auto return_type = proto->getReturnType();
  bool return_slot = UsesReturnSlot(return_type);
  if (return_slot) {
    result += ToString(ctx_.getPointerType(return_type.getUnqualifiedType()));
    result += ',';
  }
  for (auto p_ty : proto->param_types()) {
    result +=
        UsesReturnSlot(p_ty) ? GetParameterObjectType(p_ty) : ToString(p_ty);
    result += ',';
  }
  if (proto->isVariadic()) {
    result += "Box<[VaArg]>,";
  }
  result += ')';
  if (!return_type->isVoidType() && !return_slot) {
    result += std::format(" -> {}", ToString(return_type));
  }
  return result;
}

bool Converter::VisitPointerType(clang::PointerType *type) {
  if (auto proto = type->getPointeeType()->getAs<clang::FunctionProtoType>()) {
    StrCat(std::format("Option<{} {}>", keyword_unsafe_,
                       ConvertFunctionPointerType(proto)));
    return false;
  }

  auto pointee_type = type->getPointeeType();
  StrCat(pointee_type.isConstQualified() ? "*const" : "*mut");
  if (pointee_type->isRecordType() &&
      IsAbstractUserClass(pointee_type->getAsRecordDecl())) {
    StrCat(keyword::kDyn);
  }
  return Convert(pointee_type);
}

bool Converter::VisitMemberPointerType(clang::MemberPointerType *type) {
  if (type->isMemberFunctionPointer()) {
    llvm::report_fatal_error("pointers to member functions are not supported");
  }
  StrCat("DataMemberPointer");
  return false;
}

bool Converter::VisitDecayedType(clang::DecayedType *type) {
  return Convert(type->getDecayedType());
}

bool Converter::VisitTypedefType(clang::TypedefType *type) {
  return Convert(type->desugar());
}

bool Converter::VisitUsingType(clang::UsingType *type) {
  return Convert(type->desugar());
}

bool Converter::Convert(clang::Decl *decl) { return TraverseDecl(decl); }

bool Converter::VisitTranslationUnitDecl(clang::TranslationUnitDecl *decl) {
  for (auto *child : decl->decls()) {
    if (IsUserDefinedDecl(child) &&
        (IsInMainFile(child) || !decl_ids_.contains(GetID(child)))) {
      ConvertNamespaceMember(child);
      if (!hoisted_records_.empty()) {
        StrCat(hoisted_records_);
        hoisted_records_.clear();
      }
    }
  }
  EmitRequirementImpls();
  return false;
}

void Converter::EmitRequirementImpls() {
  if (!requirements_) {
    return;
  }
  std::vector<std::vector<const clang::FunctionDecl *>> impls;
  std::map<std::vector<const void *>, size_t> impl_index;
  for (const auto *method : *requirements_) {
    auto types = RuleRegistry::GetRequirementTypes(method);
    auto *self = types.front()->getAsTagDecl();
    if (!self || !IsUserDefinedDecl(self)) {
      continue;
    }
    std::vector<const void *> key{
        RuleRegistry::GetEnclosingRequirement(method)};
    for (auto type : types) {
      key.push_back(type.getCanonicalType().getAsOpaquePtr());
    }
    auto [it, inserted] = impl_index.emplace(std::move(key), impls.size());
    if (inserted) {
      impls.emplace_back();
    }
    impls[it->second].push_back(method);
  }
  for (const auto &methods : impls) {
    StrCat(GetRequirementImplHeader(methods.front()));
    PushBrace impl_brace(*this);
    EmitRequirementAliases(methods.front());
    for (const auto *method : methods) {
      EmitRequirementMethod(method);
    }
  }
}

std::string Converter::GetStoragePointerAsString(std::string object) {
  return std::format("*mut {}", object);
}

std::string Converter::GetRequirementArgAsString(clang::QualType type) {
  return IsReferenceToObject(type) ? GetReferenceMarkerAsString(type)
                                   : GetUnboxedTypeAsString(type);
}

std::vector<std::string>
Converter::GetRequirementTraitArgs(const clang::FunctionDecl *method) {
  auto types = RuleRegistry::GetRequirementTypes(method);
  auto *params = method->getPrimaryTemplate()->getTemplateParameters();
  size_t pack = types.size();
  for (unsigned i = 0; i < params->size(); ++i) {
    if (params->getParam(i)->isParameterPack()) {
      pack = i;
    }
  }
  std::vector<std::string> args;
  for (size_t i = 1; i < pack; ++i) {
    args.push_back(GetRequirementArgAsString(types[i]));
  }
  if (pack < types.size() || pack < params->size()) {
    std::string tuple = "(";
    for (size_t i = pack; i < types.size(); ++i) {
      tuple += GetRequirementArgAsString(types[i]) + ",";
    }
    args.push_back(tuple + ")");
  }
  return args;
}

std::string
Converter::GetRequirementTraitPath(const clang::FunctionDecl *method,
                                   std::vector<std::string> args) {
  auto trait = RuleRegistry::GetEnclosingRequirement(method)->getName().str();
  if (!args.empty()) {
    trait += "<" + llvm::join(args, ", ") + ">";
  }
  return trait;
}

std::string
Converter::GetRequirementImplHeader(const clang::FunctionDecl *method) {
  return std::format(
      "impl {} for {}",
      GetRequirementTraitPath(method, GetRequirementTraitArgs(method)),
      GetUnboxedTypeAsString(
          RuleRegistry::GetRequirementTypes(method).front()));
}

const clang::FunctionDecl *
Converter::GetRequirementImplMethod(const clang::FunctionDecl *callee) {
  auto types = RuleRegistry::GetRequirementTypes(callee);
  types.front() = types.front().getNonReferenceType().getUnqualifiedType();
  for (const auto *method : *requirements_) {
    if (method->getPrimaryTemplate() == callee->getPrimaryTemplate() &&
        llvm::equal(types, RuleRegistry::GetRequirementTypes(method),
                    [](clang::QualType a, clang::QualType b) {
                      return a.getCanonicalType() == b.getCanonicalType();
                    })) {
      return method;
    }
  }
  llvm::report_fatal_error(
      llvm::Twine("requirement call without an instantiated impl: ") +
      callee->getQualifiedNameAsString());
}

void Converter::ConvertRequirementCall(clang::CallExpr *expr) {
  auto *method = GetRequirementImplMethod(expr->getDirectCallee());
  assert(!method->getTemplateInstantiationPattern()->isVariadic() &&
         method->getNumParams() == expr->getNumArgs());
  auto info = CollectCallInfo(expr);
  for (auto *param : method->parameters()) {
    info.markers.push_back(
        param->getType()->isReferenceType()
            ? GetReferenceMarker(param->getType()->isRValueReferenceType())
            : nullptr);
  }
  bool block = !*keyword_unsafe_ || HoistsArgs(info);
  PushParen outer(*this, block);
  PushBrace brace(*this, block);
  EmitHoistedArgs(info);
  std::vector<std::string> inferred(GetRequirementTraitArgs(method).size(),
                                    "_");
  StrCat(std::format(
      "<{} as {}>::{}",
      GetUnboxedTypeAsString(RuleRegistry::GetRequirementTypes(method).front()),
      GetRequirementTraitPath(method, std::move(inferred)),
      method->getName().str()));
  EmitArgList(info);
}

void Converter::EmitRequirementAliases(const clang::FunctionDecl *method) {
  auto types = RuleRegistry::GetRequirementTypes(method);
  for (auto *decl : RuleRegistry::GetEnclosingRequirement(method)->decls()) {
    auto *alias = llvm::dyn_cast<clang::TypeAliasTemplateDecl>(decl);
    if (!alias) {
      continue;
    }
    auto loc = alias->getLocation();
    clang::TemplateArgumentListInfo args(loc, loc);
    auto count =
        std::min<size_t>(alias->getTemplateParameters()->size(), types.size());
    for (auto type : llvm::ArrayRef(types).take_front(count)) {
      args.addArgument(
          clang::TemplateArgumentLoc(clang::TemplateArgument(type),
                                     ctx_.getTrivialTypeSourceInfo(type, loc)));
    }
    auto type = GetSema().CheckTemplateIdType(
        clang::ElaboratedTypeKeyword::None, clang::TemplateName(alias), loc,
        args, /*Scope=*/nullptr, /*ForNestedNameSpecifier=*/false);
    if (type.isNull()) {
      llvm::report_fatal_error(llvm::Twine("the requirement alias ") +
                               alias->getName() + " is not met");
    }
    StrCat(std::format("type {} = {};", alias->getName().str(),
                       GetRequirementArgAsString(type.getCanonicalType())));
  }
}

void Converter::EmitRequirementMethod(const clang::FunctionDecl *method) {
  auto *body = clang::cast<clang::CompoundStmt>(method->getBody());
  assert(body->size() == 1 && "a requirement is one statement");
  auto *stmt = body->body_front();
  clang::VarDecl *object = nullptr;
  if (auto *decl = clang::dyn_cast<clang::DeclStmt>(stmt)) {
    assert(decl->isSingleDecl() && "a requirement declares one object");
    object = clang::cast<clang::VarDecl>(decl->getSingleDecl());
  }
  auto *expr = object ? object->getInit()
               : llvm::isa<clang::ReturnStmt>(stmt)
                   ? clang::cast<clang::ReturnStmt>(stmt)->getRetValue()
                   : clang::cast<clang::Expr>(stmt);
  auto *pattern = method->getTemplateInstantiationPattern();
  auto result = object ? object->getType() : method->getReturnType();
  bool storage = RequirementBuildsInStorage(method);
  bool has_pack =
      pattern->getNumParams() > 0 &&
      pattern->getParamDecl(pattern->getNumParams() - 1)->isParameterPack();
  unsigned fixed =
      has_pack ? pattern->getNumParams() - 1 : method->getNumParams();
  auto params = method->parameters();
  auto spell_param = [&](const clang::ParmVarDecl *param) {
    auto type = param->getType();
    return IsReferenceToObject(type) ? GetReferenceMarkerAsString(type)
                                     : ToString(type);
  };
  StrCat(keyword_unsafe_, keyword::kFn, method->getName().str());
  {
    PushParen paren(*this);
    if (storage && result->isReferenceType()) {
      StrCat(std::format(
          "__return: {},",
          GetStoragePointerAsString(GetRequirementArgAsString(result))));
    } else if (storage) {
      StrCat(GetReturnSlotParam(result));
    }
    for (auto *param : params.take_front(fixed)) {
      StrCat(std::format("{}: {},", GetNamedDeclAsString(param),
                         spell_param(param)));
    }
    if (has_pack) {
      std::string tuple = "__args: (";
      for (auto *param : params.drop_front(fixed)) {
        tuple += spell_param(param) + ",";
      }
      StrCat(tuple + ")");
    }
  }
  if (!storage && !result->isVoidType()) {
    StrCat(token::kArrow, GetRequirementArgAsString(result));
  }
  PushBrace brace(*this);
  if (has_pack) {
    std::string names;
    for (auto *param : params.drop_front(fixed)) {
      names += GetNamedDeclAsString(param) + ",";
    }
    StrCat(std::format("let ({}) = __args;", names));
  }
  for (auto *param : params) {
    if (IsReferenceToObject(param->getType())) {
      auto name = GetNamedDeclAsString(param);
      StrCat(std::format("let {} = {};", name,
                         GetReferredObjectPointer(name, param->getType())));
    }
  }
  ScopedValue push_fn(curr_function_,
                      const_cast<clang::FunctionDecl *>(method));
  PushExprKind push(*this, ExprKind::Void);
  ConvertFullExpression([&] {
    if (storage) {
      InitializeReturnSlot(result, expr);
      return;
    }
    HoistMaterializedTempBindings hoist_temps(*this);
    if (result->isVoidType()) {
      Convert(expr);
      return;
    }
    if (result->isReferenceType()) {
      StrCat(GetReferenceMarker(result->isRValueReferenceType()), "::bind");
      PushParen bind(*this);
      ConvertVarInit(result, expr);
      return;
    }
    ConvertVarInit(result, expr);
  });
}

static void DumpVerbose(const clang::Decl *decl) {
  if (auto &out = log(); &out != &llvm::nulls()) {
    decl->dump(out);
  }
}

bool Converter::VisitFunctionDecl(clang::FunctionDecl *decl) {
  if (auto method = clang::dyn_cast<clang::CXXMethodDecl>(decl)) {
    return VisitCXXMethodDecl(method);
  }
  if (!IsConvertibleFunctionDecl(decl)) {
    return false;
  }
  if (!IsInMainFile(decl) && !decl_ids_.insert(GetID(decl)).second) {
    return false;
  }
  DumpVerbose(decl);
  ScopedValue push_fn(curr_function_, decl);
  std::string function_name;
  if (decl->isMain()) {
    // main_0 is private.
    ConvertFunctionMain(decl);
    function_name = "main_0";
  } else {
    StrCat(AccessSpecifierAsString(decl->getAccess()));
    function_name = GetNamedDeclAsString(decl->getCanonicalDecl());
  }
  StrCat(keyword_unsafe_, keyword::kFn, std::move(function_name));
  {
    PushParen paren(*this);
    ConvertFunctionParameters(decl);
  }
  ConvertFunctionReturnType(decl);
  {
    PushBrace brace(*this);
    EmitFunctionPreamble(decl);
    ConvertFunctionBody(decl);
  }
  return false;
}

void Converter::EmitHoistedDecls(clang::CompoundStmt *body) {
  for (auto *child : body->body()) {
    if (auto *decl_stmt = clang::dyn_cast<clang::DeclStmt>(child)) {
      for (auto *decl : decl_stmt->decls()) {
        if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
            var && var->isLocalVarDecl() && !IsGlobalVar(var)) {
          EmitHoistedDecl(var);
        }
      }
    }
  }
}

void Converter::EmitHoistedDecl(clang::VarDecl *decl) {
  hoisted_decls_.insert(decl);
  if (ConvertVarDeclSkipInit(decl)) {
    auto *record = decl->getType()->getAsRecordDecl();
    StrCat(token::kAssign,
           record && IsUserDefinedDecl(record) &&
                   !HasValueDefaultConstructor(record)
               ? ConvertVarZeroInit(decl)
               : ConvertVarDefaultInit(decl),
           token::kSemiColon);
  }
}

void Converter::ConvertGotoBlock(clang::CompoundStmt *body) {
  HoistMaterializedTempBindings hoist_temps(*this);
  ScopedValue push(hoisted_decls_, {});
  EmitHoistedDecls(body);

  StrCat("goto_block!");
  {
    PushParen paren(*this);
    PushBrace outer(*this);
    StrCat("'__entry: ");
    std::optional<PushBrace> arm;
    arm.emplace(*this);
    for (auto *child : body->body()) {
      if (auto *label = clang::dyn_cast<clang::LabelStmt>(child)) {
        arm.reset();
        StrCat(std::format("'{}: ", label->getDecl()->getName().str()));
        arm.emplace(*this);
        Convert(label->getSubStmt());
      } else {
        Convert(child);
      }
    }
  }
  StrCat(token::kSemiColon);
}

void Converter::ConvertFunctionBody(clang::FunctionDecl *decl) {
  ConvertBodyStmts(decl->getBody());
  if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(decl)) {
    StrCat(DestroyMembers(dtor->getParent()));
  }
  if (decl->getReturnType()->isVoidType()) {
    return;
  }
  auto compound = clang::dyn_cast<clang::CompoundStmt>(decl->getBody());
  if (decl->isMain() && compound &&
      (compound->body_empty() ||
       !clang::isa<clang::ReturnStmt>(compound->body_back()))) {
    StrCat('0');
    return;
  }
  if (!compound || compound->body_empty()) {
    return;
  }
  if (CompoundHasTopLevelLabel(compound) ||
      !clang::isa<clang::ReturnStmt>(compound->body_back())) {
    StrCat(R"(panic!("ub: non-void function does not return a value"))");
  }
}

bool Converter::VisitFunctionTemplateDecl(clang::FunctionTemplateDecl *decl) {
  if (!clang::isa<clang::CXXMethodDecl>(decl->getTemplatedDecl()) &&
      !decl->isCanonicalDecl()) {
    return false;
  }
  for (auto *function_decl : decl->specializations()) {
    if (function_decl->getTemplateSpecializationKind() ==
            clang::TSK_ExplicitSpecialization ||
        IsLibraryOnlySpecialization(function_decl)) {
      continue;
    }
    VisitFunctionDecl(function_decl);
  }
  return false;
}

bool Converter::VisitVarTemplateDecl(clang::VarTemplateDecl *decl) {
  for (auto *var_decl : decl->specializations()) {
    VisitVarDecl(var_decl);
  }
  return false;
}

bool Converter::NeedsMut(const clang::VarDecl *decl, clang::QualType type,
                         llvm::StringRef name) const {
  auto *method_or_null =
      curr_function_ ? clang::dyn_cast<clang::CXXMethodDecl>(curr_function_)
                     : nullptr;
  return ((hoisted_decls_.contains(decl) || NeedsScopedDestructor(decl) ||
           (!type.isConstQualified() && !type->isReferenceType())) &&
          ((method_or_null == nullptr) || !method_or_null->isVirtual()) &&
          !IsGlobalVar(decl));
}

bool Converter::ConvertVarDeclSkipInit(clang::VarDecl *decl) {
  auto qual_type = GetConvertedVarType(decl);
  if (IsVaListType(qual_type) && decl->isLocalVarDecl()) {
    StrCat(keyword::kLet, keyword_mut_, GetNamedDeclAsString(decl),
           token::kColon);
    Convert(qual_type);
    return true;
  }

  auto name = GetNamedDeclAsString(decl);
  if (decl->isFileVarDecl()) {
    if ((decl->isThisDeclarationADefinition() ==
             clang::VarDecl::DeclarationOnly &&
         !decl->hasInit()) ||
        !globals_.insert(name).second) {
      return false;
    }
    StrCat(AccessSpecifierAsString(decl->getAccess()), keyword::kStatic,
           keyword_mut_);
    ENSURE(decl_ids_.insert(GetID(decl)).second);
    global_inits_.push_back(ForceGlobalInit(decl));
  } else if (decl->isStaticLocal()) {
    if (!globals_.insert(name).second) {
      return false;
    }
    StrCat(keyword::kStatic, keyword_mut_);
  } else if (decl->isLocalVarDecl()) {
    StrCat(keyword::kLet);
  }

  if (NeedsMut(decl, qual_type, name)) {
    // If this decl requires 'mut', print it irregardless of the model
    StrCat(keyword::kMut);
  }
  StrCat(name, token::kColon);
  if (clang::isa<clang::ParmVarDecl>(decl) && UsesReturnSlot(decl->getType())) {
    StrCat(GetParameterObjectType(decl->getType()));
    return true;
  }
  {
    PushLazyType lazy(*this, IsGlobalVar(decl) && LazyStaticInit());
    Convert(qual_type);
  }
  return true;
}

void Converter::ConvertVarDeclInitializer(clang::VarDecl *decl) {
  // Rust-only argument conversions can need temporaries even when Clang
  // supplies no ExprWithCleanups for the initializer.
  std::string declarations;
  ScopedValue scope(full_expression_temporaries_, &declarations);
  auto start = rs_code_->size();
  bool registers_destructor = NeedsStaticDestructor(decl);
  if (registers_destructor) {
    std::string type;
    {
      Buffer buf(*this);
      Convert(decl->getType());
      type = std::move(buf).str();
    }
    StrCat(std::format("{{ let __static: {} = ", type));
  }
  if (decl->hasInit()) {
    ScopedValue constant(constant_evaluated_,
                         HasConstantEvaluatedInit(ctx_, decl));
    ConvertVarInit(decl->getType(), decl->getInit());
  } else if (!clang::isa<clang::ParmVarDecl>(decl)) {
    StrCat(ConvertVarDefaultInit(decl));
  }
  if (registers_destructor) {
    StrCat(std::format(
        "; libcc2rs::register_static_destructor(|| {}); __static }}",
        StaticDestructorCall(GetNamedDeclAsString(decl))));
  }
  if (!declarations.empty()) {
    rs_code_->insert(start, "{ " + declarations);
    StrCat('}');
  }
}

void Converter::EmitHoistedInArmAssignment(clang::VarDecl *decl) {
  if (!decl->hasInit()) {
    return;
  }
  StrCat(GetNamedDeclAsString(decl), token::kAssign);
  ScopedValue extending(extending_decl_, decl);
  ScopedValue constant(constant_evaluated_,
                       HasConstantEvaluatedInit(ctx_, decl));
  ConvertFullExpression(
      [&] { ConvertVarInit(decl->getType(), decl->getInit()); });
  StrCat(token::kSemiColon);
}

bool Converter::ConvertVarDecl(clang::VarDecl *decl) {
  if (hoisted_decls_.contains(decl)) {
    EmitHoistedInArmAssignment(decl);
    return false;
  }

  HoistMaterializedTempBindings hoist_temps(*this);
  ScopedValue extending(extending_decl_, decl);
  if (decl->isLocalVarDecl() && !IsGlobalVar(decl) && decl->hasInit() &&
      ReferencesVar(decl->getInit(), decl)) {
    if (decl->getType()->isReferenceType()) {
      llvm::report_fatal_error(
          "self-referential initializer of a reference is not supported");
    }
    if (DefaultInitHasSideEffects(ctx_, decl->getType())) {
      llvm::report_fatal_error("self-referential initializer of a variable "
                               "whose default initialization has side effects "
                               "is not supported");
    }
    EmitHoistedDecl(decl);
    EmitHoistedInArmAssignment(decl);
    return false;
  }

  if (ConstructsVarInPlace(decl)) {
    EmitLocalObject(decl);
    return true;
  }

  if (!ConvertVarDeclSkipInit(decl)) {
    // Skip global variables declared extern
    return false;
  }
  ScopedValue static_init(in_const_initializer_,
                          decl->isFileVarDecl() || decl->isStaticLocal());
  StrCat(token::kAssign);
  ConvertVarDeclInitializer(decl);
  StrCat(token::kSemiColon);
  return false;
}

void Converter::ConvertGlobalVarDecl(clang::VarDecl *decl) {
  HoistMaterializedTempBindings hoist_temps(*this);
  ScopedValue extending(extending_decl_, decl);
  if (!ConvertVarDeclSkipInit(decl)) {
    // Skip global variables declared extern
    return;
  }
  ScopedValue static_init(in_const_initializer_,
                          decl->isFileVarDecl() || decl->isStaticLocal());
  StrCat(token::kAssign);
  {
    PushLazyInit lazy(*this, LazyStaticInit());
    StrCat(keyword_unsafe_);
    PushBrace push(*this);
    ConvertVarDeclInitializer(decl);
  }
  StrCat(token::kSemiColon);
}

bool Converter::VisitVarDecl(clang::VarDecl *decl) {
  if (clang::isa<clang::VarTemplatePartialSpecializationDecl>(decl) ||
      decl->getDeclContext()->isDependentContext()) {
    return false;
  }

  if (IsGlobalVar(decl)) {
    if (decl->hasInit() && ReferencesVar(decl->getInit(), decl)) {
      llvm::report_fatal_error(
          "self-referential initializer of a static variable is not supported");
    }
    ConvertGlobalVarDecl(decl);
    EmitScopedDestructor(decl);
  } else if (!ConvertVarDecl(decl)) {
    EmitScopedDestructor(decl);
  }

  if (auto *decomp = clang::dyn_cast<clang::DecompositionDecl>(decl)) {
    for (auto *binding : decomp->bindings()) {
      if (auto *holding = binding->getHoldingVar()) {
        StrCat(token::kSemiColon);
        VisitVarDecl(holding);
      }
    }
  }

  return false;
}

bool Converter::NeedsScopedDestructor(const clang::VarDecl *decl) const {
  if (!decl->isLocalVarDecl() || IsGlobalVar(decl)) {
    return false;
  }
  return VarTypeNeedsDestructor(decl->getType());
}

bool Converter::NeedsStaticDestructor(const clang::VarDecl *decl) const {
  return IsGlobalVar(decl) && !decl->getType()->isReferenceType() &&
         decl->getType().isDestructedType();
}

bool Converter::VarTypeNeedsDestructor(clang::QualType type) const {
  return !type->isReferenceType() && TemporaryNeedsDestructor(type);
}

bool Converter::TemporaryNeedsDestructor(clang::QualType type) const {
  if (auto lambda = AsLambdaClass(type);
      lambda && LambdaNeedsDestruction(lambda)) {
    return true;
  }
  return TypeNeedsDestruction(type);
}

std::string Converter::StaticDestructorCall(std::string_view name) {
  return std::format("Destructible::destroy("
                     "std::cell::LazyCell::force_mut(&mut *&raw mut {}))",
                     name);
}

void Converter::EmitScopedDestructor(const clang::VarDecl *decl) {
  if (!NeedsScopedDestructor(decl)) {
    return;
  }
  auto name = GetNamedDeclAsString(decl);
  StrCat(token::kSemiColon,
         std::format("let _dtor_{} = {}", name, DestructorGuard(name)));
}

std::string Converter::DestructorGuard(std::string_view name) {
  return std::format("std::mem::DropGuard::new(&raw mut {}, "
                     "|__p| unsafe {{ Destructible::destroy(__p) }})",
                     name);
}

bool Converter::IsPassThroughRule(clang::Expr *expr) {
  const auto *rule = RuleRegistry::GetExprRule(ctx_, expr);
  if (!rule || rule->body.size() != 1) {
    return false;
  }
  // The rule returns its argument, or a reference to it.
  auto *operand = rule->refExprOperand();
  auto &body = operand ? *operand : rule->body;
  if (body.size() != 1) {
    return false;
  }
  auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(&body[0]);
  if (!ph) {
    return false;
  }
  // A pointer to the elements of a container argument is a new pointer.
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  return !call || !ParamIsElementPtr(
                      expr,
                      RuleRegistry::GetRuleArgs(ctx_, call, call->getArgs(),
                                                call->getNumArgs())[ph->n],
                      ph->n);
}

bool Converter::RecordDerivesCopy(clang::QualType type) {
  auto decl = type->getAsRecordDecl();
  if (auto cxx = llvm::dyn_cast<clang::CXXRecordDecl>(decl);
      cxx && cxx->isLambda()) {
    return false;
  }
  if (auto rule = RuleRegistry::Search(ctx_, type).first) {
    auto &derives = rule->type_info.derives;
    return std::find(derives.begin(), derives.end(), "Copy") != derives.end();
  }
  decl = decl->getDefinition();
  if (!decl) {
    return false;
  }
  auto attrs = GetStructAttributes(decl);
  return std::find(attrs.begin(), attrs.end(), std::string_view("Copy")) !=
         attrs.end();
}

bool Converter::RecordHasCopyableFields(const clang::RecordDecl *decl) {
  if (TypeNeedsDestruction(ctx_.getCanonicalTagType(decl))) {
    return false;
  }
  for (auto f : decl->fields()) {
    if (f->getType()->isFunctionPointerType() &&
        !TypeIsCopyable(f->getType())) {
      return false;
    }

    // Look recursively into fields that are RecordDecl, or arrays of them
    if (auto field_type = ctx_.getBaseElementType(f->getType());
        field_type->getAsRecordDecl()) {
      if (!RecordDerivesCopy(field_type)) {
        return false;
      }
    }
  }

  return true;
}

bool Converter::VisitRecordDecl(clang::RecordDecl *decl) {
  DumpVerbose(decl);

  // VisitCXXRecordDecl already visited the record
  if (clang::isa<clang::CXXRecordDecl>(decl)) {
    return true;
  }

  if (!decl->isCompleteDefinition()) {
    return false;
  }

  if (!record_decls_.MarkDefined(GetRecordName(decl))) {
    return false;
  }

  EmitRustStructOrUnion(decl);

  return false;
}

void Converter::EmitRustStructOrUnion(clang::RecordDecl *decl) {
  // Enums and static variables. In rust they live outside the record
  for (auto *d : decl->decls()) {
    if (auto *enum_decl = llvm::dyn_cast<clang::EnumDecl>(d)) {
      VisitEnumDecl(enum_decl);
    }
    if (auto *var_decl = clang::dyn_cast<clang::VarDecl>(d)) {
      if (auto *def = var_decl->getDefinition();
          def && var_decl->getInstantiatedFromStaticDataMember() &&
          !var_decl->hasInit()) {
        var_decl = def;
      }
      VisitVarDecl(var_decl);
    }
    if (auto *friend_decl = clang::dyn_cast<clang::FriendDecl>(d)) {
      if (auto *fn = clang::dyn_cast_or_null<clang::FunctionDecl>(
              friend_decl->getFriendDecl());
          fn && fn->isThisDeclarationADefinition()) {
        VisitFunctionDecl(fn);
      }
      if (auto *tmpl = clang::dyn_cast_or_null<clang::FunctionTemplateDecl>(
              friend_decl->getFriendDecl())) {
        for (auto *spec : tmpl->specializations()) {
          if (spec->isThisDeclarationADefinition()) {
            VisitFunctionDecl(spec);
          }
        }
      }
    }
  }

  // Inner records. In rust they live outside the record
  for (auto *d : decl->decls()) {
    if (auto *nested = clang::dyn_cast<clang::RecordDecl>(d)) {
      if (!nested->isImplicit()) {
        inner_structs_[GetID(nested)] = GetRecordName(nested);
        if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(nested)) {
          VisitCXXRecordDecl(cxx);
        } else {
          VisitRecordDecl(nested);
        }
      }
    }
    if (auto *nested_tmpl = clang::dyn_cast<clang::ClassTemplateDecl>(d)) {
      for (auto *spec : nested_tmpl->specializations()) {
        if (IsLibraryOnlySpecialization(spec)) {
          continue;
        }
        inner_structs_[GetID(spec)] = GetRecordName(spec);
        VisitCXXRecordDecl(spec);
      }
    }
  }

  if (decl->isUnion()) {
    EmitRustUnion(decl);
    return;
  }

  // Derived traits
  if (EmitsReprCForRecords()) {
    EmitReprC(decl);
  }
  EmitDerives(decl);
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl)) {
    EmitConstructorAttrs(cxx);
  }
  EmitByteSizeAttr(decl);

  // Fields
  auto access = clang::dyn_cast<clang::CXXRecordDecl>(decl)
                    ? AccessSpecifierAsString(decl->getAccess())
                    : keyword::kPub;
  StrCat(access, keyword::kStruct, GetRecordName(decl));
  {
    PushBrace brace(*this);
    for (auto *field : decl->fields()) {
      VisitFieldDecl(field);
    }
  }

  // C++ method decls and traits
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl)) {
    ConvertCXXRecordMethods(cxx);
    ConvertVirtualMethods(cxx);
    EmitOperatorTraits(cxx);
    DeclareRecordTraits(cxx);
    AddAssignmentTraits(cxx);
    EmitIteratorTraits(cxx);
  }
  AddDefaultTrait(decl);
}

void Converter::EmitIteratorTraits(const clang::CXXRecordDecl *decl) {
  auto *traits = RuleDecls::IteratorTraits(
      *sema_, ctx_.getCanonicalTagType(decl), decl->getLocation());
  if (!traits) {
    return;
  }
  static constexpr const char *kAssociatedTypes[] = {
      "DifferenceType", "ValueType", "Pointer", "Reference",
      "IteratorCategory"};
  StrCat(keyword::kImpl, "IteratorTraits for", GetRecordName(decl));
  PushBrace impl_brace(*this);
  for (auto [name, member] :
       llvm::zip_equal(kAssociatedTypes, RuleDecls::kIteratorTraitsMembers)) {
    StrCat(std::format(
        "type {} = {};", name,
        ToString(RuleDecls::IteratorTraitsMember(*sema_, traits, member))));
  }
}

void Converter::AddAssignmentTraits(const clang::CXXRecordDecl *decl) {
  auto *method = GetWrappedCopyAssignment(decl);
  if (!method) {
    return;
  }
  auto record_name = GetRecordName(decl);
  auto param_type = method->getParamDecl(0)->getType();
  for (const auto *trait : {&kCopyAssignable, &kMoveAssignable}) {
    if (trait == &kMoveAssignable && !WrapsMoveAssignment(decl)) {
      continue;
    }
    converted_record_traits_.emplace(record_name, trait->name);
    const auto &spelling = GetRecordTraitSpelling(*trait);
    StrCat(keyword::kImpl, trait->name, "for", record_name);
    PushBrace impl_brace(*this);
    StrCat(GetAssignmentTraitSignature(*trait));
    PushBrace fn_brace(*this);
    // An argument by value is constructed from the source.
    clang::QualType source_type = ctx_.getCanonicalTagType(decl);
    if (trait == &kCopyAssignable) {
      source_type.addConst();
    }
    auto arg = GetReferredObjectPointer(
        "src", ctx_.getLValueReferenceType(source_type));
    if (!param_type->isReferenceType()) {
      StrCat(std::format("object!(__o, {}, {}::bind({}));", record_name,
                         GetReferenceMarker(trait == &kMoveAssignable), arg));
      arg = GetReturnSlotArg(GetPlacementReceiver("__o"));
      if (UsesReturnSlot(param_type)) {
        arg = std::format("{}::bind({})", GetParameterObjectMarker(), arg);
      }
    }
    StrCat(std::format("{}::{}({}, {});", GetUFCSName(method),
                       GetMethodName(method), spelling.receiver, arg),
           GetReturnSlotArg(spelling.receiver));
  }
}

std::string
Converter::GetAssignmentTraitSignature(const RecordTrait &trait) const {
  return std::format("unsafe fn {}(this: *mut Self, src: {}) -> *mut Self",
                     trait.method, GetCopyOrMoveSourceType(trait));
}

std::string Converter::GetCopyOrMoveSourceType(const RecordTrait &trait,
                                               std::string_view self) const {
  if (&trait == &kMoveConstructible || &trait == &kMoveAssignable) {
    return std::format("{}<{}>", GetReferenceMarker(true), self);
  }
  return std::format("{}<Const<{}>>", GetReferenceMarker(false), self);
}

void Converter::ConvertTemplateInstantiatedCtors(clang::CXXRecordDecl *decl) {
  for (auto c : GetTemplateInstantiatedCtors(decl)) {
    if (decl_ids_.contains(GetID(c))) {
      continue;
    }
    StrCat(keyword::kImpl, GetRecordName(decl));
    PushBrace brace(*this);
    VisitCXXMethodDecl(c);
  }
}

void Converter::ConvertLateInstantiatedMethods(clang::CXXRecordDecl *decl) {
  auto predicate = [](clang::CXXMethodDecl *method) {
    return IsEmittableMethod(method) && method->hasBody() &&
           !decl_ids_.contains(GetMethodID(method));
  };
  ConvertCXXMethodDecls(
      decl, std::format("{} {}", keyword::kImpl, GetRecordName(decl)),
      predicate);
  ConvertCopyOrMoveTraitImpls(decl, predicate);
}

void Converter::ConvertCopyOrMoveTraitImpls(
    const clang::CXXRecordDecl *decl,
    bool (*predicate)(clang::CXXMethodDecl *)) {
  ForEachMethod(decl, [&](clang::CXXMethodDecl *method) {
    if (predicate(method) && GetMethodTrait(method) &&
        !IsDerivedCopyOrMove(method)) {
      VisitCXXMethodDecl(method);
    }
  });
}

void Converter::ConvertCopyOrMoveTraitImpl(clang::CXXMethodDecl *method,
                                           const RecordTrait &trait) {
  std::string body;
  {
    Buffer buf(*this);
    ConvertCXXMethodDecl(method);
    body = std::move(buf).str();
  }
  if (body.empty()) {
    return;
  }
  converted_record_traits_.emplace(GetRecordName(method->getParent()),
                                   trait.name);
  StrCat(keyword::kImpl, trait.name, "for", GetRecordName(method->getParent()));
  PushBrace brace(*this);
  StrCat(body);
}

void Converter::ConvertCXXRecordMethods(clang::CXXRecordDecl *decl) {
  ConvertCXXMethodDecls(
      decl, std::format("{} {}", keyword::kImpl, GetRecordName(decl)),
      IsEmittableMethod);
  ConvertCopyOrMoveTraitImpls(decl, IsEmittableMethod);
}

std::string Converter::DestroyMembers(const clang::CXXRecordDecl *decl) {
  std::string out;
  for (auto *field : FieldsToDestroy(decl)) {
    auto name = GetNamedDeclAsString(field);
    out += std::format("Destructible::destroy(&raw mut (*this).{});\n", name);
  }
  return out;
}

void Converter::EmitDerives(const clang::RecordDecl *decl) {
  if (clang::isa<clang::CXXRecordDecl>(decl)) {
    StrCat("#[derive(TypeTraits)]");
    for (auto *attribute : GetTrueTypeTraits(decl)) {
      StrCat(std::format("#[{}]", attribute));
    }
  }
  StrCat("#[derive(");
  for (auto *attr : GetStructAttributes(decl)) {
    StrCat(attr, ',');
  }
  StrCat(")]");
  if (auto methods = GetDerivedCopyOrMoves(decl); !methods.empty()) {
    StrCat("#[memberwise(");
    for (auto *method : methods) {
      StrCat(method, ',');
    }
    StrCat(")]");
  }
  if (auto *record = clang::dyn_cast<clang::CXXRecordDecl>(decl);
      record && IsCpp17Allocator(record)) {
    StrCat("#[derive(Cpp17Allocator)]");
    for (auto *name : {"value_type", "size_type", "difference_type"}) {
      if (auto type = GetAllocatorMemberType(record, name); !type.isNull()) {
        StrCat(std::format("#[{}({})]", name, GetUnboxedTypeAsString(type)));
      }
    }
    for (auto *fact : GetTrueAllocatorFacts(GetSema(), record)) {
      StrCat(std::format("#[{}]", fact));
    }
  }
}

void Converter::EmitReprC(clang::RecordDecl *decl) {
  if (decl->hasAttr<clang::AlignedAttr>()) {
    StrCat(std::format("#[repr(C, align({}))]",
                       ctx_.getTypeAlign(ctx_.getCanonicalTagType(decl)) / 8));
    return;
  }
  StrCat("#[repr(C)]");
}

void Converter::EmitRustUnion(clang::RecordDecl *decl) {
  EmitReprC(decl);
  EmitDerives(decl);

  StrCat(keyword::kPub, keyword::kUnion, GetRecordName(decl));
  {
    PushBrace brace(*this);
    if (decl->field_empty()) {
      StrCat("__empty: u8,");
    }
    for (auto *field : decl->fields()) {
      VisitFieldDecl(field);
    }
  }

  AddDefaultTrait(decl);
}

bool Converter::VisitCXXRecordDecl(clang::CXXRecordDecl *decl) {
  DumpVerbose(decl);

  if (!IsConvertibleCXXRecordDecl(decl)) {
    return false;
  }

  if (!decl->isStruct() && !decl->isClass() && !decl->isUnion()) {
    // FIXME: improve error handling
    assert(0 && "unsupported record kind");
    return false;
  }

  if (!decl->isUnion()) {
    ConvertTemplateInstantiatedCtors(decl);
  }

  if (!record_decls_.MarkDefined(GetRecordName(decl))) {
    // Other translation units may instantiate members this one did not.
    if (!decl->isUnion() && !decl->isAbstract()) {
      ConvertLateInstantiatedMethods(decl);
    }
    return false;
  }

  if (decl->isAbstract()) {
    ConvertAbstractClass(decl);
    return false;
  }

  if (!decl->isUnion()) {
    DefineImplicitMembers(*sema_, decl);
    InstantiateAllocatorMembers(*sema_, decl);
  }
  EmitRustStructOrUnion(decl);
  return false;
}

bool Converter::VisitCXXMethodDecl(clang::CXXMethodDecl *decl) {
  DumpVerbose(decl);
  if (!ShouldConvertMethod(decl)) {
    return false;
  }
  if (decl->getDescribedFunctionTemplate() || decl->isDependentContext() ||
      (!decl->isPureVirtual() && !decl->hasBody())) {
    return false;
  }
  if (!decl_ids_.insert(GetMethodID(decl)).second) {
    return false;
  }
  ScopedValue push_fn(curr_function_, decl);

  if (auto *trait = GetMethodTrait(decl)) {
    ConvertCopyOrMoveTraitImpl(decl, *trait);
    return false;
  }
  if (decl->isOutOfLine() && !decl->overridden_methods().empty()) {
    return ConvertOutOfLineVirtualMethod(decl);
  }
  if (decl->isOutOfLine() && !decl->isTemplateInstantiation()) {
    return ConvertOutOfLineMethod(decl);
  }
  return ConvertCXXMethodDecl(decl);
}

bool Converter::ShouldConvertMethod(const clang::CXXMethodDecl *decl) {
  return IsConvertibleCXXMethodDecl(decl);
}

bool Converter::ConvertOutOfLineMethod(clang::CXXMethodDecl *decl) {
  StrCat(keyword::kImpl, GetRecordName(decl->getParent()));
  PushBrace impl_brace(*this);
  return ConvertCXXMethodDecl(decl);
}

std::string Converter::GetMethodName(const clang::CXXMethodDecl *decl) {
  if (auto *trait = GetMethodTrait(decl)) {
    return trait->method;
  }
  if (auto method = GetInitMethod(decl)) {
    return *method;
  }
  if (clang::isa<clang::CXXDestructorDecl>(decl)) {
    return kDestructorName;
  }
  if (const char *name = GetCopyOrMoveName(decl);
      name && CanUseCopyOrMoveName(decl, name)) {
    return name;
  }
  if (IsOverloadedMethod(decl)) {
    return GetOverloadedFunctionName(decl);
  }
  if (auto *conversion = clang::dyn_cast<clang::CXXConversionDecl>(decl)) {
    auto name = GetConversionName(conversion);
    bool shared = llvm::any_of(
        conversion->getParent()->methods(),
        [&](const clang::CXXMethodDecl *method) {
          auto *other = clang::dyn_cast<clang::CXXConversionDecl>(method);
          return other &&
                 other->getCanonicalDecl() != conversion->getCanonicalDecl() &&
                 GetConversionName(other) == name;
        });
    return shared ? name + std::format("_{}", GetMethodIndex(conversion))
                  : name;
  }
  return GetNamedDeclAsString(decl);
}

std::string
Converter::GetConversionName(const clang::CXXConversionDecl *decl) const {
  auto name = "to_" + GetUnsafeTypeAsString(decl->getConversionType());
  ToIdentifier(name);
  return HasMethodNamed(decl->getParent(), name) ? GetFunctionBaseName(decl)
                                                 : name;
}

bool Converter::ConvertCXXMethodDecl(clang::CXXMethodDecl *decl) {
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(decl)) {
    return VisitCXXConstructorDecl(ctor);
  }

  bool is_trait = GetMethodTrait(decl);
  if (!is_trait && (decl->isStatic() ||
                    (!decl->isVirtual() && !decl->getParent()->isAbstract()))) {
    StrCat(AccessSpecifierAsString(decl->getAccess()));
  }
  StrCat(keyword_unsafe_, keyword::kFn, GetMethodName(decl));

  {
    PushParen paren(*this);
    if (decl->isImplicitObjectMemberFunction()) {
      StrCat(GetSelfMaybeWithMut(decl), token::kComma);
    }
    ConvertFunctionParameters(decl);
  }
  ConvertFunctionReturnType(decl);
  if (decl->isPureVirtual()) {
    StrCat(token::kSemiColon);
  } else {
    PushBrace body(*this);
    EmitFunctionPreamble(decl);
    ConvertFunctionBody(decl);
  }
  return false;
}

std::string Converter::GetSelfMaybeWithMut(const clang::CXXMethodDecl *decl) {
  bool is_mut = MethodNeedsMutableReceiver(decl);
  if (GetRecordTrait(decl) || IsMethodOnPtr(decl)) {
    return is_mut ? "this: *mut Self" : "this: *const Self";
  }
  return is_mut ? "&mut self" : "&self";
}

std::string Converter::GetCtorName(clang::CXXConstructorDecl *decl) {
  if (auto method = GetInitMethod(decl)) {
    return *method;
  }
  if (decl->isCopyOrMoveConstructor()) {
    if (const char *name = GetCopyOrMoveName(decl);
        CanUseCopyOrMoveName(decl, name)) {
      return name;
    }
    return std::format("construct_{}", GetCtorIndex(decl));
  }
  return GetNumberOfConvertingCtors(decl->getParent()) != 1
             ? std::format("construct_{}", GetCtorIndex(decl))
             : kConstructName;
}

bool Converter::VisitCXXConstructorDecl(clang::CXXConstructorDecl *decl) {
  if (!IsConvertedConstructor(decl) || IsDerivedCopyOrMove(decl)) {
    return false;
  }
  ScopedValue push_fn(curr_function_, decl);

  StrCat(AccessSpecifierAsString(decl->getAccess()));
  StrCat(keyword_unsafe_, keyword::kFn, GetCtorName(decl));
  {
    PushParen paren(*this);
    StrCat(GetConstructorSelf(), token::kComma);
    ConvertFunctionParameters(decl);
  }
  {
    PushBrace brace(*this);
    ConvertCXXConstructorBody(decl);
  }

  return false;
}

void Converter::ConvertCXXConstructorBody(clang::CXXConstructorDecl *decl) {
  EmitFunctionPreamble(decl);
  if (ConstructsDefaultValue(decl)) {
    StrCat("this.write(<Self as Default>::default());");
    return;
  }
  EmitConstructorInit(decl);
  ConvertBodyStmts(decl->getBody());
}

void Converter::EmitConstructorInit(clang::CXXConstructorDecl *decl) {
  if (decl->isDelegatingConstructor()) {
    auto *init = (*decl->init_begin())->getInit();
    if (BuildsInStorage(init)) {
      ConstructInPlace(init, GetDelegatingReceiver());
      return;
    }
    StrCat("this.write");
    {
      PushParen paren(*this);
      Convert((*decl->init_begin())->getInit());
    }
    StrCat(token::kSemiColon);
    return;
  }
  EmitConstructorFieldInits(decl);
}

void Converter::EmitConstructorFieldInits(clang::CXXConstructorDecl *decl) {
  const auto *record_decl = decl->getParent();
  auto *definition_or_null = decl->getDefinition();
  assert(definition_or_null);
  auto *definition = clang::cast<clang::CXXConstructorDecl>(definition_or_null);

  for (const auto *field : record_decl->fields()) {
    auto field_name = GetNamedDeclAsString(field);
    auto *init = GetFieldInitializer(definition, field);
    if (init && BuildsInStorage(init)) {
      ConstructInPlace(init, GetFieldPlacementReceiver(field_name));
      continue;
    }
    std::string value;
    {
      Buffer buf(*this);
      ConvertFieldInit(field, init);
      value = std::move(buf).str();
    }
    StrCat(ConvertConstructorFieldWrite(field_name, value));
  }
}

std::string
Converter::ConvertConstructorFieldWrite(const std::string &field_name,
                                        const std::string &value) {
  return std::format("(&raw mut (*this).{}).write({});", field_name, value);
}

bool Converter::VisitFieldDecl(clang::FieldDecl *decl) {
  auto access_spec = AccessSpecifierAsString(decl->getAccess());
  auto field_name = GetNamedDeclAsString(decl);
  StrCat(access_spec, std::move(field_name), token::kColon);
  Convert(decl->getType());
  StrCat(token::kComma);
  return false;
}

void Converter::ConvertDeclContext(clang::DeclContext *decl) {
  for (auto *child : decl->decls()) {
    if (IsInMainFile(child) || !decl_ids_.contains(GetID(child))) {
      ConvertNamespaceMember(child);
    }
  }
}

void Converter::ConvertNamespaceMember(clang::Decl *decl) {
  if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
      var && var->isImplicit()) {
    VisitVarDecl(var);
  } else {
    Convert(decl);
  }
}

bool Converter::VisitNamespaceDecl(clang::NamespaceDecl *decl) {
  ConvertDeclContext(decl);
  return false;
}

bool Converter::VisitLinkageSpecDecl(clang::LinkageSpecDecl *decl) {
  ConvertDeclContext(decl);
  return false;
}

bool Converter::VisitTypedefDecl([[maybe_unused]] clang::TypedefDecl *decl) {
  return false;
}

bool Converter::VisitTypeAliasDecl(clang::TypeAliasDecl *) { return false; }

bool Converter::VisitTypeAliasTemplateDecl(clang::TypeAliasTemplateDecl *) {
  return false;
}

bool Converter::VisitStaticAssertDecl(clang::StaticAssertDecl *decl) {
  auto *assert_expr = decl->getAssertExpr();
  if (assert_expr->isValueDependent()) {
    return false;
  }
  std::string condition;
  if (assert_expr->getType()->isBooleanType() &&
      IsRustConstEvaluableExpr(assert_expr)) {
    condition = ToString(assert_expr);
  } else {
    bool value = false;
    ENSURE(assert_expr->EvaluateAsBooleanCondition(value, ctx_,
                                                   /*InConstantContext=*/true));
    condition = value ? keyword::kTrue : keyword::kFalse;
  }
  StrCat(std::format("const _: () = assert!({}{});", condition,
                     GetAssertMessageAsString(assert_expr, ctx_)));
  return false;
}

bool Converter::VisitConceptDecl(clang::ConceptDecl *) { return false; }

static bool IsaSemiColonStmt(const clang::Stmt *stmt) {
  switch (stmt->getStmtClass()) {
  case clang::Stmt::IfStmtClass:
  case clang::Stmt::WhileStmtClass:
  case clang::Stmt::DoStmtClass:
  case clang::Stmt::ForStmtClass:
  case clang::Stmt::CompoundStmtClass:
  case clang::Stmt::CXXForRangeStmtClass:
  case clang::Stmt::CaseStmtClass:
  case clang::Stmt::DefaultStmtClass:
    return false;
  default:
    return true;
  }
}

bool Converter::Convert(clang::Stmt *stmt) {
  PushExprKind push(*this, ExprKind::Void);
  bool exited_visit = false;
  if (stmt &&
      (clang::isa<clang::Expr>(stmt) || clang::isa<clang::ReturnStmt>(stmt))) {
    ConvertFullExpression([&] { exited_visit = TraverseStmt(stmt); });
  } else {
    exited_visit = TraverseStmt(stmt);
  }
  if (stmt && IsaSemiColonStmt(stmt)) {
    StrCat(token::kSemiColon);
  }
  return exited_visit;
}

void Converter::ConvertBody(clang::Stmt *body) {
  PushBrace brace(*this);
  ConvertBodyStmts(body);
}

void Converter::ConvertBodyStmts(clang::Stmt *body) {
  auto *compound = clang::dyn_cast_or_null<clang::CompoundStmt>(body);
  if (!compound) {
    Convert(body);
    return;
  }
  if (CompoundHasTopLevelLabel(compound)) {
    ConvertGotoBlock(compound);
    return;
  }
  for (auto *child : compound->body()) {
    Convert(child);
  }
}

bool Converter::VisitCompoundStmt(clang::CompoundStmt *stmt) {
  ConvertBody(stmt);
  return false;
}

bool Converter::VisitDeclStmt(clang::DeclStmt *stmt) {
  for (auto *decl : stmt->decls()) {
    auto *var = clang::dyn_cast<clang::VarDecl>(decl);
    if (clang::isa<clang::TagDecl>(decl) || (var && var->isStaticLocal())) {
      Buffer buf(*this);
      Convert(decl);
      hoisted_records_ += std::move(buf).str();
      continue;
    }
    if (var && IsAliasOfInit(ctx_, var)) {
      continue;
    }
    if (var && var->isLocalExternDecl()) {
      continue;
    }
    if (var && var->isImplicit()) {
      VisitVarDecl(var);
    } else {
      Convert(decl);
    }
    StrCat(token::kSemiColon);
  }
  return false;
}

bool Converter::VisitReturnStmt(clang::ReturnStmt *stmt) {
  ScopedValue return_value(return_value_, stmt->getRetValue());
  auto return_type = curr_function_->getReturnType();
  if (auto *value = stmt->getRetValue(); value && UsesReturnSlot(return_type)) {
    InitializeReturnSlot(return_type, value);
    StrCat(keyword::kReturn, token::kSemiColon);
    return false;
  }
  if (!return_type->isVoidType()) {
    HoistMaterializedTempBindings hoist_temps(*this);
    StrCat(keyword::kReturn);
    ConvertVarInit(return_type, stmt->getRetValue());
  } else {
    Convert(stmt->getRetValue());
    StrCat(token::kSemiColon, keyword::kReturn, token::kSemiColon);
  }
  return false;
}

void Converter::InitializeReturnSlot(clang::QualType type, clang::Expr *value) {
  std::string_view slot = "__return";
  if (BuildsInStorage(value)) {
    ConstructInPlace(value, GetReturnSlotReceiver(slot));
    return;
  }
  HoistMaterializedTempBindings hoist_temps(*this);
  StrCat(slot, ".write");
  {
    PushParen paren(*this);
    if (type->isReferenceType()) {
      StrCat(GetReferenceMarker(type->isRValueReferenceType()), "::bind");
    }
    PushParen bind(*this, type->isReferenceType());
    ConvertVarInit(type, value);
  }
  StrCat(token::kSemiColon);
}

bool Converter::VisitGotoStmt(clang::GotoStmt *stmt) {
  StrCat(std::format("goto!('{})", stmt->getLabel()->getName().str()));
  return false;
}

void Converter::ConvertCondition(clang::Expr *cond) {
  ConvertFullExpression([&] { ConvertBoolOperand(cond); });
}

void Converter::ConvertBoolOperand(clang::Expr *operand) {
  PushExprKind push(*this, ExprKind::RValue);
  Convert(NormalizeToBool(operand, ctx_));
}

void Converter::ConvertIfCondition(clang::Expr *cond) {
  ScopedValue scope(borrows_, borrows_);
  ConvertCondition(cond);
}

bool Converter::VisitIfStmt(clang::IfStmt *stmt) {
  if (stmt->isConsteval()) {
    ConvertBody(constant_evaluated_ != stmt->isNegatedConsteval()
                    ? stmt->getThen()
                    : stmt->getElse());
    return false;
  }

  // The variables of the init statement and of the condition are only
  // visible in the if.
  auto *cond_var = stmt->getConditionVariableDeclStmt();
  PushBrace scope(*this, stmt->getInit() || cond_var);
  Convert(stmt->getInit());
  Convert(cond_var);

  if (bool taken = false;
      !stmt->getConditionVariable() && !stmt->getCond()->isValueDependent() &&
      stmt->getCond()->EvaluateAsBooleanCondition(taken, ctx_)) {
    ConvertBody(taken ? stmt->getThen() : stmt->getElse());
    return false;
  }

  // The branch that is not the likely one, if either is, is cold.
  auto likelihood =
      clang::Stmt::getLikelihood(stmt->getThen(), stmt->getElse());
  auto convert_branch = [&](clang::Stmt *branch, bool cold) {
    PushBrace brace(*this);
    if (cold) {
      StrCat("std::hint::cold_path();");
    }

    if (auto *attributed =
            clang::dyn_cast_or_null<clang::AttributedStmt>(branch)) {
      branch = attributed->getSubStmt();
    }
    if (branch) {
      ConvertBodyStmts(branch);
    }
  };

  StrCat(keyword::kIf);
  ConvertCondition(stmt->getCond());
  convert_branch(stmt->getThen(), likelihood == clang::Stmt::LH_Unlikely);

  if (stmt->hasElseStorage() || likelihood == clang::Stmt::LH_Likely) {
    StrCat(keyword::kElse);
    if (likelihood != clang::Stmt::LH_Likely &&
        clang::isa_and_nonnull<clang::IfStmt>(stmt->getElse())) {
      Convert(stmt->getElse());
    } else {
      convert_branch(stmt->getElse(), likelihood == clang::Stmt::LH_Likely);
    }
  }
  return false;
}

// The path through an unlikely statement is cold.
bool Converter::VisitAttributedStmt(clang::AttributedStmt *stmt) {
  if (clang::Stmt::getLikelihood(stmt) == clang::Stmt::LH_Unlikely) {
    StrCat("std::hint::cold_path();");
  }
  Convert(stmt->getSubStmt());
  return false;
}

bool Converter::VisitWhileStmt(clang::WhileStmt *stmt) {
  ScopedValue break_loop(break_label_, "");
  StrCat("'loop_:");
  ScopedValue no_inc(continue_for_, false);
  if (auto *cond_var = stmt->getConditionVariableDeclStmt()) {
    StrCat(keyword::kLoop);
    PushBrace loop_brace(*this);
    ConvertConditionVariableTest(cond_var, stmt->getCond());
    ConvertBodyStmts(stmt->getBody());
    return false;
  }
  StrCat(keyword::kWhile);
  ConvertCondition(stmt->getCond());
  ConvertBody(stmt->getBody());
  return false;
}

// The condition variable is created and destroyed on each iteration.
void Converter::ConvertConditionVariableTest(clang::DeclStmt *cond_var,
                                             clang::Expr *cond) {
  Convert(cond_var);
  StrCat(keyword::kIf, token::kNot);
  {
    PushParen paren(*this);
    ConvertCondition(cond);
  }
  StrCat("{ break; }");
}

bool Converter::VisitDoStmt(clang::DoStmt *stmt) {
  ScopedValue break_loop(break_label_, "");
  const char *control_var = "__do_while";
  StrCat(keyword::kLet, "mut", control_var, token::kAssign, keyword::kTrue,
         token::kSemiColon);
  StrCat("'loop_:", keyword::kWhile, control_var, "||");
  {
    PushParen paren(*this);
    ConvertCondition(stmt->getCond());
  }
  {
    PushBrace loop_brace(*this);
    StrCat(control_var, token::kAssign, keyword::kFalse, token::kSemiColon);
    ScopedValue no_inc(continue_for_, false);
    ConvertBodyStmts(stmt->getBody());
  }
  return false;
}

bool Converter::VisitForStmt(clang::ForStmt *stmt) {
  ScopedValue break_loop(break_label_, stmt->getInc() ? "'loop_" : "");
  // The variables of the init statement are only visible in the for.
  PushBrace scope(*this, stmt->getInit() &&
                             clang::isa<clang::DeclStmt>(stmt->getInit()));
  Convert(stmt->getInit());
  StrCat("'loop_:");
  auto *cond_var = stmt->getConditionVariableDeclStmt();
  if (cond_var) {
    StrCat(keyword::kLoop);
  } else {
    StrCat(keyword::kWhile);
    if (stmt->getCond() == nullptr) {
      StrCat("true");
    } else {
      ConvertCondition(stmt->getCond());
    }
  }
  {
    PushBrace brace(*this);
    if (cond_var) {
      ConvertConditionVariableTest(cond_var, stmt->getCond());
    }
    {
      ScopedValue inc(continue_for_, stmt->getInc() != nullptr);
      // Leaving the body, including via continue, destroys its locals before
      // the increment. The condition variable stays alive through the
      // increment.
      if (continue_for_) {
        StrCat("'for_body:");
      }
      PushBrace body(*this, continue_for_);
      ConvertBodyStmts(stmt->getBody());
    }
    Convert(stmt->getInc());
    StrCat(token::kSemiColon);
  }
  return false;
}

bool Converter::VisitCXXForRangeStmt(clang::CXXForRangeStmt *stmt) {
  ScopedValue break_loop(break_label_, "");
  PushBrace scope(*this);
  Convert(stmt->getInit());
  Convert(stmt->getRangeStmt());
  auto *begin =
      clang::cast<clang::VarDecl>(stmt->getBeginStmt()->getSingleDecl());
  auto *end = clang::cast<clang::VarDecl>(stmt->getEndStmt()->getSingleDecl());
  auto name = GetNamedDeclAsString(begin);
  StrCat("'loop_:");
  StrCat(keyword::kFor, name, keyword::kIn, "Iterator::new(",
         ConvertFreshRValue(begin->getInit()), token::kComma,
         ConvertFreshRValue(end->getInit()), ')');
  {
    PushBrace brace(*this);
    ScopedValue no_inc(continue_for_, false);
    Convert(stmt->getLoopVarStmt());
    ConvertBodyStmts(stmt->getBody());
  }
  return false;
}

bool Converter::VisitBreakStmt([[maybe_unused]] clang::BreakStmt *stmt) {
  StrCat(keyword::kBreak, break_label_);
  return false;
}

bool Converter::VisitContinueStmt([[maybe_unused]] clang::ContinueStmt *stmt) {
  if (continue_for_) {
    StrCat(keyword::kBreak, "'for_body");
  } else {
    StrCat(keyword::kContinue, "'loop_");
  }
  return false;
}

bool Converter::Convert(clang::Expr *expr,
                        std::optional<clang::QualType> implicit_convert_to) {
  if (expr && implicit_convert_to) {
    auto to = *implicit_convert_to;
    if (NeedsImplicitPointeeCast(*this, expr, to)) {
      // A new object is allocated of the pointee type instead, as a pointer
      // to an object of another type may not own it.
      if (auto *alloc =
              clang::dyn_cast<clang::CXXNewExpr>(expr->IgnoreParenImpCasts());
          alloc && !alloc->isArray() && to->isPointerType() &&
          alloc->getAllocatedType()->isScalarType()) {
        ScopedValue pointee(new_pointee_, std::optional(to->getPointeeType()));
        return Convert(expr);
      }
      StrCat(ConvertPointeeCast(ToString(expr), expr, to));
      return false;
    }
    auto from =
        IgnoreTransparentStdCall(ctx_, expr)->IgnoreImplicit()->getType();
    if (NeedsImplicitScalarCast(ctx_, from, to)) {
      std::string str;
      {
        Buffer buf(*this);
        {
          PushParen inner(*this, Mapper::Contains(ctx_, expr));
          Convert(expr);
        }
        str = std::move(buf).str();
      }
      StrCat(ConvertScalarCast(std::move(str), from, to));
      return false;
    }
  }
  computed_expr_type_ = ComputedExprType::Unknown;
  ScopedValue inline_args(inline_temporaries_,
                          inline_temporaries_ && !IsUserCall(ctx_, expr));
  bool result = TraverseStmt(expr);
  if (expr && computed_expr_type_ == ComputedExprType::Unknown) {
    expr->dump();
    assert(false && "computed_expr_type_ not set");
  }
  return result;
}

bool Converter::VisitExprWithCleanups(clang::ExprWithCleanups *expr) {
  if (ForwardsStorage(expr, expr->getSubExpr())) {
    Convert(expr->getSubExpr());
    return false;
  }
  ConvertFullExpression([&] { Convert(expr->getSubExpr()); });
  return false;
}

void Converter::ConvertFullExpression(llvm::function_ref<void()> convert) {
  ScopedValue inline_args(inline_temporaries_, false);
  std::string declarations;
  ScopedValue scope(full_expression_temporaries_, &declarations);
  auto start = rs_code_->size();
  convert();
  if (!declarations.empty()) {
    rs_code_->insert(start, "{ " + declarations);
    StrCat('}');
  }
}

bool Converter::VisitMaterializeTemporaryExpr(
    clang::MaterializeTemporaryExpr *expr) {
  // A temporary bound to a reference variable lives as long as the variable.
  bool extended = IsExtendedTemporary(expr);
  // A consuming conversion moves the temporary into its result instead.
  if (isFreshRValue() || (!extended && !full_expression_temporaries_)) {
    return true;
  }
  if (!isAddrOf()) {
    if (isLValue()) {
      EmitPointee(std::format("({})", ConvertFreshPointer(expr)),
                  expr->getType(), /*fresh=*/true);
      return false;
    }
    if (!expr->getType().isDestructedType() &&
        !GetTemporaryPlacementInitializer(ctx_, expr, expr->getType())) {
      return true;
    }
    StrCat(DerefPtrExpr(ConvertFreshPointer(expr), expr->getType()));
    SetValueFreshness(expr->getType());
    return false;
  }
  EmitFresh(CreateTemporary(expr, ctx_.getLValueReferenceType(expr->getType()))
                .Expression());
  return false;
}

std::string Converter::ConvertScalarCast(std::string str, clang::QualType from,
                                         clang::QualType to) {
  if (GetUnsafeTypeAsString(from) == GetUnsafeTypeAsString(to)) {
    return str;
  }

  Buffer buf(*this);
  {
    PushParen paren(*this);
    StrCat(str);
    ConvertCast(to, from);
  }
  MarkFresh();
  return std::move(buf).str();
}

std::string Converter::ConvertPointeeCast(std::string str,
                                          const clang::Expr *from,
                                          clang::QualType to) {
  auto pointee = GetExprPointee(ctx_, from, to);
  if (to->isFunctionPointerType()) {
    return std::format("std::mem::transmute::<{}, {}>({})",
                       ToString(ctx_.getPointerType(pointee)), ToString(to),
                       str);
  }
  if (to->getPointeeType().isConstQualified()) {
    pointee = pointee.withConst();
  }
  auto target = GetUnsafeTypeAsString(to->getPointeeType());
  if (to->isReferenceType() && !isAddrOf()) {
    return std::format("*(&raw {} {}).cast::<{}>()",
                       pointee.isConstQualified() ? "const" : "mut", str,
                       target);
  }
  MarkFresh();
  return std::format("({} as {}).cast::<{}>()", str,
                     GetUnsafeTypeAsString(ctx_.getPointerType(pointee)),
                     target);
}

static bool IsCharPointer(const clang::Expr *expr) {
  auto *ptr = expr->getType()->getAs<clang::PointerType>();
  return ptr && ptr->getPointeeType()->isCharType();
}

bool Converter::GetFmtArg(clang::Expr *arg, std::string &fmt,
                          std::string &fmt_args, const char *&fmt_trait,
                          std::string &fmt_width) {
  if (auto *str_lit =
          clang::dyn_cast<clang::StringLiteral>(arg->IgnoreImplicit())) {
    if (!IsAsciiStringLiteral(str_lit)) {
      return false;
    }
    auto str = GetEscapedStringLiteral(arg);
    std::string_view trim(str);
    // Delete " from string
    trim.remove_prefix(1);
    trim.remove_suffix(1);
    fmt += trim;
  } else if (auto ch = GetEscapedUTF8CharLiteral(arg); !ch.empty()) {
    fmt += std::move(ch);
  } else if (IsStdFunction(arg, "endl")) {
    fmt += "\\n";
  } else if (IsStdFunction(arg, "hex")) {
    fmt_trait = "x";
  } else if (IsStdFunction(arg, "dec")) {
    fmt_trait = "";
  } else if (IsStdFunction(arg, "setw")) {
    fmt_width = Trim(ToString(arg));
  } else if (!arg->getType()->isCharType() && !IsCharPointer(arg) &&
             Mapper::Map(*this, arg->getType()) !=
                 std::format("Vec<{}>", CharRustType())) {
    fmt += ("{:" + fmt_width + fmt_trait + "}");
    fmt_width.clear(); // Reset setw after first usage
    auto arg_str = ToString(arg);
    if (arg->getType()->isBooleanType()) {
      arg_str = std::format("({} as u8)", std::move(arg_str));
    }
    fmt_args += std::move(arg_str) + ", ";
  } else {
    return false;
  }
  return true;
}

bool Converter::GetRawArg(clang::Expr *arg,
                          std::vector<std::string> &raw_args) {
  if (arg->getType()->isCharType()) {
    raw_args.push_back("&[" + ToString(arg) + " as u8]");
  } else if (Mapper::Map(*this, arg->getType()) ==
             std::format("Vec<{}>", CharRustType())) {
    // The string, without its terminator, evaluated once.
    PushExprKind push(*this, ExprKind::RValue);
    raw_args.push_back("&(" + ToString(arg) +
                       ").split_last().unwrap().1.iter().map(|&c| c as "
                       "u8).collect::<Vec<u8>>()");
  } else if (IsStdFunction(arg, "endl")) {
    raw_args.push_back("b\"\\n\"");
  } else if (clang::isa<clang::StringLiteral>(arg->IgnoreImplicit())) {
    raw_args.push_back("b" + GetEscapedStringLiteral(arg));
  } else if (IsCharPointer(arg)) {
    // Not formatted, as the bytes need not be UTF-8.
    PushExprKind push(*this, ExprKind::RValue);
    raw_args.push_back(GetCStrBytes(ToString(arg)));
  } else {
    return false;
  }
  return true;
}

std::string Converter::ConvertStream(clang::Expr *expr) {
  return ToString(expr);
}

std::string Converter::GetCStrBytes(std::string_view ptr) const {
  return std::format(
      "::std::ffi::CStr::from_ptr({} as *const libc::c_char).to_bytes()", ptr);
}

void Converter::ConvertCallToOstream(clang::CallExpr *expr) {
  clang::Expr *stream = nullptr;
  auto collect_args = [expr, &stream]() -> std::vector<clang::Expr *> {
    std::vector<clang::Expr *> result;
    auto *current = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
    if (!current) {
      return {};
    }

    while (current) {
      result.push_back(current->getArg(1));
      if (auto *next =
              clang::dyn_cast<clang::CXXOperatorCallExpr>(current->getArg(0));
          next && IsCallToOstream(next)) {
        current = next;
      } else {
        stream = current->getArg(0);
        break;
      }
    }

    std::reverse(result.begin(), result.end());
    return result;
  };

  std::vector<clang::Expr *> args = collect_args();
  if (args.empty()) {
    return;
  }

  std::string fmt;
  const char *fmt_trait = "";
  std::string fmt_width;
  std::string fmt_args;
  std::vector<std::string> raw_args;
  std::string stream_str = ConvertStream(stream);
  size_t arg_count = args.size();

  // The pieces are written at once, as the stream is not buffered.
  auto write_raw_args = [&]() {
    if (raw_args.size() == 1) {
      StrCat(stream_str, ".write_all(", raw_args.front(), ");");
    } else if (!raw_args.empty()) {
      std::string pieces;
      for (const auto &piece : raw_args) {
        pieces += std::format("({} as &[u8]),", piece);
      }
      StrCat(stream_str, ".write_all(&([", pieces, "].concat()));");
    }
    raw_args.clear();
  };

  auto write_fmt_args = [&]() {
    if (!fmt_args.empty() || !fmt.empty()) {
      StrCat("write!(", stream_str, ',',
             std::format(R"("{}",)", std::move(fmt)), std::move(fmt_args),
             ");");
      fmt_args.clear();
      fmt.clear();
    }
  };

  size_t i = 0;
  while (i < arg_count) {
    while (i < arg_count &&
           GetFmtArg(args[i], fmt, fmt_args, fmt_trait, fmt_width))
      ++i;
    write_fmt_args();
    while (i < arg_count && GetRawArg(args[i], raw_args))
      ++i;
    write_raw_args();
  }

  assert(*fmt_trait == '\0' && "Stream state was not restored after call");
}

void Converter::ConvertVariadicArg(clang::Expr *arg) {
  PushExprKind push(*this, ExprKind::RValue);
  Convert(arg);
  if (arg->getType()->isFunctionPointerType()) {
    StrCat(".map_or(::std::ptr::null_mut(), |f| f as *mut ::libc::c_void)");
  }
}

void Converter::ConvertVAArgCall(clang::CallExpr *expr) {
  if (IsBuiltinVaStart(expr)) {
    StrCat(ToString(expr->getArg(0)->IgnoreImpCasts()), "= __args.as_ptr()");
    return;
  }
  if (IsBuiltinVaEnd(expr)) {
    // va_end is a no-op
    return;
  }
  if (IsBuiltinVaCopy(expr)) {
    StrCat(ToString(expr->getArg(0)->IgnoreImpCasts()), '=',
           ToString(expr->getArg(1)->IgnoreImpCasts()), ".clone()");
    return;
  }
}

bool Converter::VisitCallExpr(clang::CallExpr *expr) {
  if ((IsReturnSlotCall(expr) || IsSlotRuleCall(expr)) &&
      ConvertInBlockStorage(expr)) {
    return false;
  }
  if (ConvertSpecialCall(expr)) {
    return false;
  }
  std::optional<TempMaterializationCtx> temps;
  std::string str;
  {
    Buffer buf(*this);
    temps = ConvertCallExpr(expr);
    str = std::move(buf).str();
  }
  EmitCallResult(expr, std::move(str), temps ? &*temps : nullptr);
  return false;
}

bool Converter::ConvertSpecialCall(clang::CallExpr *expr) {
  if (IsConstantEvaluatedQuery(expr)) {
    EmitBoolLiteral(constant_evaluated_);
    return true;
  }

  if (IsBuiltinVaStart(expr) || IsBuiltinVaEnd(expr) || IsBuiltinVaCopy(expr)) {
    ConvertVAArgCall(expr);
    MarkFresh();
    return true;
  }

  // p->~T() on a scalar is a no-op
  if (clang::isa<clang::CXXPseudoDestructorExpr>(
          expr->getCallee()->IgnoreParenImpCasts())) {
    MarkFresh();
    return true;
  }

  // p->~T() is a no-op when T has nothing to destruct
  if (auto *dtor = clang::dyn_cast_or_null<clang::CXXDestructorDecl>(
          expr->getCalleeDecl());
      dtor &&
      !TypeNeedsDestruction(ctx_.getCanonicalTagType(dtor->getParent()))) {
    MarkFresh();
    return true;
  }

  if (auto conversion = clang::dyn_cast_or_null<clang::CXXConversionDecl>(
          expr->getCalleeDecl());
      conversion && conversion->getParent()->isLambda()) {
    ConvertLambdaToFunctionPointer(clang::cast<clang::CXXMemberCallExpr>(expr)
                                       ->getImplicitObjectArgument(),
                                   conversion);
    return true;
  }

  if (IsTransparentStdCall(ctx_, expr)) {
    Convert(expr->getArg(0));
    return true;
  }

  // The remaining calls are converted as rules say, if there is one.
  if (Mapper::Contains(ctx_, expr)) {
    return false;
  }

  if (IsImplicitAssignmentCall(expr)) {
    auto *call = clang::cast<clang::CXXMemberCallExpr>(expr);
    ConvertAssignment(call->getImplicitObjectArgument(), call->getArg(0), "=");
    return true;
  }

  if (auto *opcall = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
      opcall && !IsUserOperatorCall(opcall)) {
    ConvertCXXOperatorCallExpr(opcall);
    return true;
  }
  return false;
}

bool Converter::ExprMapsValueToPointer(const clang::CallExpr *expr) const {
  return Mapper::Contains(ctx_, expr) && !expr->getType()->isPointerType() &&
         RuleRegistry::MapsToPointer(ctx_, expr->getType());
}

void Converter::EmitCallResult(clang::CallExpr *expr, std::string str,
                               const TempMaterializationCtx *temps) {
  bool deref = (GetReturnTypeOfFunction(expr)->isReferenceType() ||
                (temps && IsReferenceType(expr))) &&
               !isAddrOf() && !isVoid() && !ExprMapsValueToPointer(expr);
  // The dereference is in the block of the temporaries, so they are still
  // alive, as is the read of a field of the result.
  if (deref && !(temps && Mapper::IsRefExpr(ctx_, expr))) {
    Buffer buf(*this);
    EmitDeref(std::move(str), expr->getType());
    str = std::move(buf).str();
  }
  if (deref && DeferTemporaries(expr, temps)) {
    StrCat(str);
  } else if (deref && temps && !temps->temporary_bindings.empty() &&
             Mapper::IsRefExpr(ctx_, expr) && full_expression_temporaries_) {
    // The temporaries live through the full expression, and so the place is
    // reached through a pointer to it, as a place in their block is not one.
    StrCat(std::format(
        "(*{})",
        temps->Wrap(std::format(
            "&raw {} {}", expr->getType().isConstQualified() ? "const" : "mut",
            str))));
  } else {
    StrCat(temps ? temps->Wrap(std::move(str)) : str);
  }
  if (deref) {
    SetValueFreshness(expr->getType());
  } else if (!temps || !IsPassThroughRule(expr)) {
    MarkFresh();
  }
}

void Converter::ConvertLambdaToFunctionPointer(
    clang::Expr *lambda, const clang::CXXConversionDecl *conversion) {
  EmitLambdaFunctionPointer(AsLambdaClass(lambda->getType()),
                            AsLambdaCallOperator(conversion));
}

void Converter::EmitLambdaFunctionPointer(const clang::CXXRecordDecl *lambda,
                                          clang::CXXMethodDecl *call_operator) {
  StrCat("Some");
  PushParen paren(*this);
  ConvertLambdaClosure(lambda, call_operator);
  MarkFresh();
}

void Converter::ConvertLambdaCall(clang::CallExpr *expr,
                                  const clang::CXXRecordDecl *lambda) {
  StrCat(ConvertRValue(GetCallee(expr)));
  if (lambda->isGenericLambda()) {
    auto call_operator = expr->getDirectCallee();
    auto proto = call_operator->getType()->castAs<clang::FunctionProtoType>();
    StrCat(std::format(".spec::<{}>({})", ConvertFunctionPointerType(proto),
                       GetLambdaSpecializationIndex(call_operator)));
  }
  StrCat(".call");
}

void Converter::EmitFnPtrCall(clang::CallExpr *expr) {
  auto callee = GetCallee(expr);
  if (auto lambda = AsLambdaClass(callee->getType())) {
    ConvertLambdaCall(expr, lambda);
    return;
  }
  {
    PushParen paren(*this);
    Convert(callee);
  }
  StrCat(".unwrap()");
}

std::string Converter::GetFunctionRefName(const clang::FunctionDecl *fn_decl) {
  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(fn_decl)) {
    if (method->isStatic()) {
      return std::format("{}::{}", GetRecordName(method->getParent()),
                         GetMethodName(method));
    }
    if (method->isExplicitObjectMemberFunction()) {
      return std::format("{}::{}", GetUFCSName(method), GetMethodName(method));
    }
  }
  return Mapper::MapFunctionName(ctx_, fn_decl);
}

void Converter::ConvertFunctionToFunctionPointer(
    const clang::FunctionDecl *fn_decl) {
  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(fn_decl);
      method && method->isLambdaStaticInvoker()) {
    assert(!method->getParent()->isGenericLambda());
    EmitLambdaFunctionPointer(method->getParent(),
                              method->getParent()->getLambdaCallOperator());
    return;
  }
  EmitFresh(std::format("Some({})", GetFunctionRefName(fn_decl)));
}

std::string Converter::ConvertFnPtrCallee(clang::Expr *arg) {
  PushExprKind push(*this, ExprKind::Callee);
  Buffer buf(*this);
  Convert(arg);
  return std::move(buf).str();
}

std::string Converter::ConvertFnPtrPlaceholder(clang::Expr *arg) {
  auto proto =
      arg->getType()->getPointeeType()->getAs<clang::FunctionProtoType>();
  return std::format("({} as {} {})", ConvertFnPtrCallee(arg), keyword_unsafe_,
                     ConvertFunctionPointerType(proto));
}

Converter::CallInfo Converter::CollectCallInfo(clang::CallExpr *expr) {
  using Kind = CallArg::Kind;

  CallInfo info;
  info.expr = expr;
  auto callee = GetCallee(expr);
  unsigned arg_begin = 0;
  if (auto op_call = llvm::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
    if (auto method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(
            op_call->getDirectCallee());
        method && !method->isExplicitObjectMemberFunction()) {
      arg_begin = 1;
    }
  }

  auto decl = expr->getCalleeDecl();
  const auto *function = decl ? decl->getAsFunction() : nullptr;
  const clang::FunctionProtoType *proto = nullptr;
  if (!function) {
    auto callee_ty = callee->getType().getDesugaredType(ctx_);
    if (auto ptr_ty = callee_ty->getAs<clang::PointerType>()) {
      proto = ptr_ty->getPointeeType()->getAs<clang::FunctionProtoType>();
    }
  }
  if (!function && !proto) {
    llvm::report_fatal_error(
        "Either function decl or function prototype should be known");
  }

  unsigned num_args = expr->getNumArgs() - arg_begin;
  unsigned num_named_params =
      function ? function->getNumParams() : proto->getNumParams();
  info.is_variadic = function ? function->isVariadic() : proto->isVariadic();
  info.is_fn_ptr_call =
      !function || AsLambdaClass(callee->getType()) ||
      clang::isa<clang::SubstNonTypeTemplateParmExpr>(
          clang::IgnoreExprNodes(callee, clang::IgnoreParensSingleStep,
                                 clang::IgnoreImplicitCastsSingleStep));
  info.is_libc_passthrough = RuleRegistry::IsLibcPassthrough(ctx_, expr);

  for (unsigned i = 0; i < num_named_params && i < num_args; ++i) {
    auto *arg = expr->getArg(i + arg_begin);
    if (auto *default_arg = clang::dyn_cast<clang::CXXDefaultArgExpr>(arg)) {
      arg = default_arg->getExpr();
    }
    CallArg ca{
        .param_name =
            function && !function->getParamDecl(i)->getName().empty()
                ? ("_" + GetNamedDeclAsString(function->getParamDecl(i)))
                : ("_arg" + std::to_string(i)),
        .param_type = function ? function->getParamDecl(i)->getType()
                               : proto->getParamType(i),
        .expr = arg,
        .kind = (IsLiteral(arg) || info.is_libc_passthrough) ? Kind::Inline
                                                             : Kind::Hoisted,
    };
    bool is_materialize = clang::isa<clang::MaterializeTemporaryExpr>(arg);
    if (UsesReturnSlot(ca.param_type)) {
      ca.kind = Kind::Materialized;
    } else if (is_materialize && ca.param_type->isReferenceType()) {
      ca.kind = Kind::Materialized;
    } else if (is_materialize) {
      ca.kind = Kind::Inline;
    }
    info.args.push_back(std::move(ca));
  }

  if (info.is_variadic) {
    for (unsigned i = num_named_params; i < num_args; ++i) {
      info.variadic_args.push_back(expr->getArg(i + arg_begin));
    }
  }

  // Inline arguments that don't alias
  clang::Expr *receiver = GetCallObject(expr);
  for (auto &ca : info.args) {
    if (ca.kind != Kind::Hoisted) {
      continue;
    }
    bool aliases = receiver && ArgsMayConflict(ca.expr, receiver);
    for (const auto &other : info.args) {
      if (&other != &ca && ArgsMayConflict(ca.expr, other.expr)) {
        aliases = true;
        break;
      }
    }
    if (!aliases) {
      ca.kind = Kind::Inline;
    }
  }

  return info;
}

void Converter::ConvertParamTy(clang::QualType param_type, clang::Expr *expr) {
  {
    PushExprKind push(*this, ExprKind::AddrOf, param_type->isReferenceType());
    ConvertVarInit(param_type, expr);
  }
  ConvertParamTyConstCast(param_type, expr);
}

void Converter::ConvertFunctionPointerTransmute(clang::Expr *expr,
                                                clang::QualType type) {
  StrCat("std::mem::transmute::<");
  Convert(expr->getType());
  StrCat(',');
  Convert(type);
  StrCat(">(");
  Convert(expr);
  StrCat(')');
}

void Converter::ConvertParamTyConstCast(clang::QualType param_type,
                                        clang::Expr *expr) {
  if (!param_type->isPointerType() || !expr->getType()->isPointerType() ||
      IsVaListType(param_type) || IsVaListType(expr->getType())) {
    return;
  }
  if (auto *suffix = GetConstCastSuffix(param_type->getPointeeType(),
                                        expr->getType()->getPointeeType())) {
    StrCat(suffix);
  }
}

void Converter::EmitHoistedArgs(CallInfo &info) {
  using Kind = CallArg::Kind;
  for (auto &ca : info.args) {
    switch (ca.kind) {
    case Kind::Hoisted:
      StrCat(
          std::format("let {}: {} =", ca.param_name, ToString(ca.param_type)));
      ConvertParamTy(ca.param_type, ca.expr);
      StrCat(";");
      break;
    case Kind::Materialized: {
      if (auto *operand = GetOperatorParameterObject(ca.expr)) {
        ca.ref_temp_name = GetNamedDeclAsString(operand);
        break;
      }
      auto temporary = CreateTemporary(ca.expr, ca.param_type);
      StrCat(temporary.binding);
      ca.param_name = std::move(temporary.name);
      ca.ref_temp_name = std::move(temporary.ref);
      break;
    }
    case Kind::Inline:
      break;
    }
  }
}

std::string Converter::ConvertArg(const clang::Expr *call,
                                  llvm::function_ref<void()> convert) {
  bool outer_borrows = std::exchange(borrows_, false);
  std::string arg;
  {
    Buffer buf(*this);
    convert();
    arg = std::move(buf).str();
  }
  if (borrows_ && MayHaveSideEffects(ctx_, call)) {
    borrows_ = outer_borrows;
    return std::format("{{ {} }}", MakeFresh(std::move(arg)));
  }
  borrows_ |= outer_borrows;
  return arg;
}

void Converter::EmitArgList(const CallInfo &info) {
  using Kind = CallArg::Kind;
  PushParen call_args(*this);

  if (!ufcs_receiver_.empty()) {
    StrCat(std::exchange(ufcs_receiver_, std::string()), token::kComma);
  }

  if (IsReturnSlotCall(info.expr)) {
    assert(in_place_.expr == info.expr);
    StrCat(in_place_.receiver, token::kComma);
  }

  // The move operator= is picked by an rvalue reference source.
  auto *method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(
      info.expr->getDirectCallee());
  bool moved = method && GetRecordTrait(method) == &kMoveAssignable;
  for (unsigned i = 0; i < info.args.size(); i++) {
    const auto &ca = info.args[i];
    const char *marker = moved                     ? GetReferenceMarker(true)
                         : i < info.markers.size() ? info.markers[i]
                                                   : nullptr;
    if (marker) {
      StrCat(marker, "::bind");
    }
    PushParen moved_paren(*this, marker != nullptr);
    switch (ca.kind) {
    case Kind::Hoisted:
      StrCat(ca.param_name);
      break;
    case Kind::Materialized:
      if (UsesReturnSlot(ca.param_type)) {
        StrCat(std::format("{}::bind({})", GetParameterObjectMarker(),
                           ca.ref_temp_name));
      } else {
        StrCat(ca.ref_temp_name);
      }
      break;
    case Kind::Inline: {
      StrCat(ConvertArg(info.expr,
                        [&] { ConvertParamTy(ca.param_type, ca.expr); }));

      if (info.is_libc_passthrough) {
        StrCat(std::format("as {}", Mapper::GetParamType(*this, info.expr, i)));
      }
      break;
    }
    }

    StrCat(token::kComma);
  }

  if (info.is_variadic) {
    if (!info.is_libc_passthrough) {
      StrCat("Box::new");
    }
    PushParen box(*this, !info.is_libc_passthrough);
    PushBracket push(*this, !info.is_libc_passthrough);
    EmitVariadicArgs(info.variadic_args, !info.is_libc_passthrough);
  }
}

void Converter::EmitVariadicArgs(llvm::ArrayRef<clang::Expr *> args,
                                 bool into_va_arg) {
  for (auto *arg : args) {
    {
      PushParen p(*this);
      ConvertVariadicArg(arg);
    }
    if (into_va_arg) {
      StrCat(".into()");
    }
    StrCat(token::kComma);
  }
}

void Converter::EmitCall(CallInfo &&info) {
  EmitHoistedArgs(info);

  if (info.is_fn_ptr_call) {
    EmitFnPtrCall(info.expr);
  } else if (info.is_libc_passthrough) {
    auto *direct_callee = info.expr->getDirectCallee();
    assert(direct_callee);
    StrCat("libc::", direct_callee->getName());
  } else {
    PushExprKind push(*this, ExprKind::Callee);
    Convert(GetCallee(info.expr));
  }

  EmitArgList(info);
}

void Converter::ConvertGenericCallExpr(clang::CallExpr *expr) {
  auto info = CollectCallInfo(expr);
  // The refcount model ends the borrows of the arguments with the call.
  bool block = !*keyword_unsafe_ || HoistsArgs(info);
  PushParen outer(*this, block);
  PushBrace brace(*this, block);
  EmitCall(std::move(info));
}

bool Converter::HoistsArgs(const CallInfo &info) {
  return llvm::any_of(info.args, [](const CallArg &arg) {
    return arg.kind != CallArg::Kind::Inline;
  });
}

std::string Converter::GetUFCSName(const clang::CXXMethodDecl *method) const {
  if (auto *trait = GetRecordTrait(method)) {
    return trait->name;
  }
  return GetRecordName(method->getParent());
}

const RecordTraitSpelling &
Converter::GetRecordTraitSpelling(const RecordTrait &trait) const {
  return trait.unsafe;
}

void Converter::ConvertUserOperatorCall(clang::CXXOperatorCallExpr *expr) {
  auto *callee = expr->getDirectCallee();
  auto info = CollectCallInfo(expr);
  // A call needs a block only if it binds its arguments first, or, in the
  // refcount model, to end the borrows of its arguments with it.
  bool block = HoistsArgs(info) || (!isVoid() && !*keyword_unsafe_);
  PushParen outer(*this, block);
  PushBrace brace(*this, block);
  EmitHoistedArgs(info);
  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(callee)) {
    if (method->isInstance()) {
      SetUFCSReceiver(expr->getArg(0), false, method);
    }
    StrCat(GetUFCSName(method), token::kDoubleColon, GetMethodName(method));
  } else {
    StrCat(GetNamedDeclAsString(callee->getCanonicalDecl()));
  }
  EmitArgList(info);
}

void Converter::ConvertAssignCall(clang::CallExpr *expr,
                                  const clang::CXXMethodDecl *method) {
  using Kind = CallArg::Kind;
  auto info = CollectCallInfo(expr);
  // The assign macro is an expression, in a block only if it binds its
  // arguments first.
  bool block = HoistsArgs(info);
  PushParen outer(*this, block);
  PushBrace brace(*this, block);
  EmitHoistedArgs(info);
  // The objects are written as in C++: a bound reference is dereferenced,
  // and a source that is not an object of the class is reached from the
  // pointer to it.
  const auto &arg = info.args[0];
  std::string src;
  if (arg.kind == Kind::Hoisted) {
    src = std::format("*{}", arg.param_name);
  } else if (arg.kind == Kind::Materialized) {
    src = arg.param_name;
  } else if (auto *object = const_cast<clang::Expr *>(
                                IgnoreTransparentStdCall(ctx_, arg.expr))
                                ->IgnoreParenNoopCasts(ctx_);
             object->isGLValue() && !IsTemporaryObject(ctx_, object) &&
             object->getType()->getAsCXXRecordDecl() == method->getParent()) {
    src = ConvertObjectOperand(object);
  } else {
    src = std::format("*{}", ConvertArg(expr, [&] {
                        ConvertParamTy(arg.param_type, arg.expr);
                      }));
  }
  if (GetRecordTrait(method) == &kMoveAssignable) {
    src = std::format("{}({})", GetReferenceMarker(true), src);
  }
  std::string dst;
  if (auto *member = clang::dyn_cast<clang::CXXMemberCallExpr>(expr)) {
    auto *callee = clang::cast<clang::MemberExpr>(member->getCallee());
    dst = ConvertObjectOperand(callee->getBase(), callee->isArrow());
  } else {
    dst = ConvertObjectOperand(expr->getArg(0));
  }
  StrCat(std::format("assign!({} = {})", dst, src));
}

std::optional<Converter::TempMaterializationCtx>
Converter::ConvertCallExpr(clang::CallExpr *expr) {
  auto *callee = expr->getCallee();

  if (IsBuiltinConstantP(callee)) {
    clang::APValue V;
    StrCat(expr->getArg(0)->isCXX11ConstantExpr(ctx_
#if CLANG_VERSION_MAJOR >= 24
                                                ,
                                                V
#endif
                                                )
               ? token::kOne
               : token::kZero);
  } else if (Mapper::Contains(ctx_, expr) &&
             !RuleRegistry::IsLibcPassthrough(ctx_, expr)) {
    auto **args = expr->getArgs();
    auto num_args = expr->getNumArgs();
    auto ctx = CollectRefBindingTempArgs(expr);
    StrCat(GetMappedAsString(expr, args, num_args, &ctx));
    return ctx;
  } else if (auto *method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(
                 expr->getDirectCallee());
             method && (GetRecordTrait(method) == &kCopyAssignable ||
                        GetRecordTrait(method) == &kMoveAssignable)) {
    ConvertAssignCall(expr, method);
  } else if (auto *opcall = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
    // Calls to other operators are converted by VisitCallExpr.
    assert(IsUserOperatorCall(opcall));
    ConvertUserOperatorCall(opcall);
  } else if (auto *direct = expr->getDirectCallee();
             direct && RuleRegistry::GetEnclosingRequirement(direct)) {
    ConvertRequirementCall(expr);
  } else {
    ConvertGenericCallExpr(expr);
  }
  return std::nullopt;
}

static std::string getTypedLiteral(const char *num, std::string_view type) {
  if (type.contains("::")) {
    // Not a builtin type
    return std::format("({} as {})", num, type);
  }
  return std::format("{}_{}", num, type);
}

std::string Converter::getIntegerLiteral(clang::IntegerLiteral *expr,
                                         bool incl_type,
                                         const clang::QualType *type) {
  auto value = GetIntegerLiteralValue(ctx_, expr, type, CharRustTypeIsSigned());
  llvm::SmallString<16> num_as_string;
  value.toString(num_as_string, 10);
  if (num_as_string[0] != '-' && !incl_type) {
    if (type && (*type)->isFloatingType() &&
        num_as_string.find('.') == llvm::StringRef::npos) {
      num_as_string += ".0";
    }
    return std::string(num_as_string);
  }

  auto ty = type ? *type : expr->getType();
  auto type_as_string = GetUnsafeTypeAsString(ty);

  if (ty->isFloatingType() || incl_type) {
    return getTypedLiteral(num_as_string.c_str(), type_as_string);
  }

  return static_cast<std::string>(num_as_string);
}

bool Converter::VisitIntegerLiteral(clang::IntegerLiteral *expr) {
  if (auto str = GetMappedAsString(expr); !str.empty()) {
    EmitFresh(str);
    return false;
  }
  EmitFresh(
      getIntegerLiteral(expr, Mapper::Map(*this, expr->getType()) != "i32"));
  return false;
}

bool Converter::VisitFloatingLiteral(clang::FloatingLiteral *expr) {
  EmitFresh(GetNumAsString(expr->getValue()));
  return false;
}

bool Converter::VisitCharacterLiteral(clang::CharacterLiteral *expr) {
  std::string ch;
  if (expr->getKind() != clang::CharacterLiteralKind::Ascii) {
    ch = std::to_string(expr->getValue());
  } else {
    auto uc = static_cast<unsigned char>(expr->getValue());
    ch = (uc > 0x7F ? "b'" : "'") + GetEscapedCharLiteral(expr->getValue()) +
         '\'';
  }
  {
    PushParen paren(*this);
    StrCat(ch, keyword::kAs, ToStringBase(expr->getType()));
  }
  MarkFresh();
  return false;
}

std::string Converter::GetEscapedUTF8CharLiteral(clang::Expr *expr) const {
  auto char_expr =
      clang::dyn_cast<clang::CharacterLiteral>(expr->IgnoreCasts());
  if (!char_expr) {
    return {};
  }
  std::string ch = GetEscapedCharLiteral(char_expr->getValue());
  auto start = reinterpret_cast<const llvm::UTF8 *>(ch.data());
  auto end = reinterpret_cast<const llvm::UTF8 *>(start + ch.size());
  return llvm::isLegalUTF8String(&start, end) ? std::move(ch) : "";
}

std::string Converter::GetEscapedStringLiteral(clang::Expr *expr,
                                               uint64_t pad_nulls) const {
  auto str_expr = clang::dyn_cast<clang::StringLiteral>(expr->IgnoreCasts());
  assert(str_expr);
  auto raw = str_expr->getString();
  std::string out;
  out.push_back('"');
  for (unsigned char c : raw) {
    out += GetEscapedCharLiteral(static_cast<char>(c));
  }
  for (uint64_t i = 0; i < pad_nulls; ++i) {
    out += "\\0";
  }
  out.push_back('"');
  return out;
}

bool Converter::IsArrayInitContext() const {
  return !curr_init_type_.empty() && curr_init_type_.back()->isArrayType();
}

std::string
Converter::GetCodeUnitArrayLiteral(const clang::StringLiteral *expr) {
  auto elem_type =
      ToStringBase(ctx_.getAsArrayType(expr->getType())->getElementType());
  uint64_t len = expr->getLength();
  uint64_t total = len + 1;
  if (IsArrayInitContext()) {
    if (auto *arr_ty = ctx_.getAsConstantArrayType(curr_init_type_.back())) {
      total = std::max(arr_ty->getSize().getZExtValue(), len);
    }
  }
  std::string out = "[";
  for (uint64_t i = 0; i < total; ++i) {
    out += std::format("{} as {}, ", i < len ? expr->getCodeUnit(i) : 0,
                       elem_type);
  }
  out += ']';
  return out;
}

std::string Converter::GetSourceFileAsString(clang::QualType type) {
  return std::format("concat!(file!(), \"\\0\").as_ptr() as {}",
                     ToString(type));
}

bool Converter::VisitSourceLocExpr(clang::SourceLocExpr *expr) {
  switch (expr->getIdentKind()) {
  case clang::SourceLocIdentKind::Line:
    EmitFresh(std::format("line!() as {}", ToString(expr->getType())));
    return false;
  case clang::SourceLocIdentKind::File:
    EmitFresh(GetSourceFileAsString(expr->getType()));
    return false;
  case clang::SourceLocIdentKind::Function: {
    auto value = expr->EvaluateInContext(ctx_, nullptr);
    auto *str = clang::cast<clang::StringLiteral>(
        value.getLValueBase().get<const clang::Expr *>());
    Convert(clang::ImplicitCastExpr::Create(
        ctx_, expr->getType(), clang::CK_ArrayToPointerDecay,
        const_cast<clang::StringLiteral *>(str), nullptr, clang::VK_PRValue,
        clang::FPOptionsOverride()));
    return false;
  }
  default:
    assert(0 && "unsupported SourceLocExpr");
    return false;
  }
}

std::string Converter::GetCharArrayLiteral(const clang::StringLiteral *expr) {
  std::string out = "(&[";
  for (char c : expr->getString()) {
    auto value = CharRustTypeIsSigned()
                     ? std::to_string(static_cast<signed char>(c))
                     : std::to_string(static_cast<unsigned char>(c));
    out += getTypedLiteral(value.c_str(), CharRustType()) + ", ";
  }
  out += getTypedLiteral("0", CharRustType()) + "])";
  return out;
}

bool Converter::VisitStringLiteral(clang::StringLiteral *expr) {
  if (IsCodeUnitStringLiteral(expr)) {
    EmitFresh(GetCodeUnitArrayLiteral(expr));
    return false;
  }

  auto init_type = curr_init_type_.empty()
                       ? clang::QualType()
                       : curr_init_type_.back().getNonReferenceType();
  if (!init_type.isNull() && init_type->isArrayType()) {
    if (auto *arr_ty = ctx_.getAsConstantArrayType(init_type)) {
      uint64_t arr_size = arr_ty->getSize().getZExtValue();
      if (expr->getString().empty()) {
        StrCat(std::format("[0 as libc::c_char; {}]", arr_size));
        MarkFresh();
        return false;
      }
      uint64_t pad = arr_size > expr->getString().size()
                         ? arr_size - expr->getString().size()
                         : 0;
      EmitFresh(std::format("std::mem::transmute(*b{})",
                            GetEscapedStringLiteral(expr, pad)));
      return false;
    }
    EmitFresh(std::format("std::mem::transmute(*b{})",
                          GetEscapedStringLiteral(expr, 1)));
    return false;
  }
  std::string literal;
  if (expr->getString().contains('\0')) {
    literal = GetCharArrayLiteral(expr);
  } else {
    literal = std::format("c{}", GetEscapedStringLiteral(expr, 0));
  }
  // A pointer to the array.
  if (isAddrOf()) {
    literal = std::format("{}.as_ptr().cast::<{}>()", literal,
                          ToString(expr->getType()));
  }
  EmitFresh(literal);
  return false;
}

bool Converter::VisitCXXBoolLiteralExpr(clang::CXXBoolLiteralExpr *expr) {
  EmitBoolLiteral(expr->getValue());
  return false;
}

void Converter::EmitBoolLiteral(bool value) {
  EmitFresh(value ? keyword::kTrue : keyword::kFalse);
}

bool Converter::VisitCXXNoexceptExpr(clang::CXXNoexceptExpr *expr) {
  EmitBoolLiteral(expr->getValue());
  return false;
}

void Converter::ConvertIntegerToEnumeralCast(clang::Expr *to,
                                             clang::Expr *from) {
  // Short circuit `(X as i32) as Enum` to `X`
  if (auto ref =
          clang::dyn_cast<clang::DeclRefExpr>(from->IgnoreParenImpCasts())) {
    if (auto ec = clang::dyn_cast<clang::EnumConstantDecl>(ref->getDecl())) {
      auto src_enum = clang::dyn_cast<clang::EnumDecl>(ec->getDeclContext());
      auto dst_enum = to->getType()->getAs<clang::EnumType>();
      if (src_enum && dst_enum && dst_enum->getDecl() == src_enum) {
        EmitFresh(EnumeratorName(ec));
        return;
      }
    }
  }
  PushParen paren(*this);
  {
    PushParen inner(*this);
    Convert(from);
  }
  StrCat(keyword::kAs, GetUnsafeTypeAsString(to->getType()));
  MarkFresh();
}

void Converter::ConvertIntegralToBooleanCast(clang::ImplicitCastExpr *expr) {
  auto sub_expr = expr->getSubExpr();
  auto *stripped = sub_expr->IgnoreParenImpCasts();

  if (auto *enum_type = sub_expr->getType()->getAs<clang::EnumType>();
      enum_type && enum_type->getDecl()->getIntegerType()->isBooleanType()) {
    Convert(sub_expr);
    return;
  }

  if (auto binop = clang::dyn_cast<clang::BinaryOperator>(stripped);
      binop && (binop->isComparisonOp() || binop->isLogicalOp())) {
    // Comparisons and logical ops produce a bool, which C makes an int.
    PushParen paren(*this);
    ConvertBinaryOperator(binop);
    return;
  }
  if (auto *unop = clang::dyn_cast<clang::UnaryOperator>(stripped);
      unop && unop->getOpcode() == clang::UO_LNot) {
    Convert(NormalizeToBool(unop, ctx_));
    return;
  }
  if (auto *literal = clang::dyn_cast<clang::IntegerLiteral>(stripped)) {
    EmitFresh(literal->getValue().isZero() ? keyword::kFalse : keyword::kTrue);
    return;
  }

  PushParen paren(*this);
  Convert(sub_expr);
  StrCat(token::kDiff);
  EmitFresh(sub_expr->getType()->isFloatingType() ? "0.0" : "0");
}

bool Converter::IsCastRedundantInRust(clang::Expr *expr,
                                      clang::QualType target_type) {
  auto target = GetUnsafeTypeAsString(target_type);
  if (const auto *rule = RuleRegistry::GetExprRule(ctx_, expr)) {
    return rule->return_type.type == target;
  }
  return GetUnsafeTypeAsString(expr->getType()) == target;
}

bool Converter::VisitCXXBindTemporaryExpr(clang::CXXBindTemporaryExpr *expr) {
  if (ForwardsStorage(expr, expr->getSubExpr())) {
    return true;
  }
  if (isVoid() && full_expression_temporaries_) {
    auto temporary = CreateTemporary(
        expr->getSubExpr(), ctx_.getLValueReferenceType(expr->getType()));
    PushBrace block(*this);
    StrCat(temporary.binding);
    MarkFresh();
    return false;
  }
  return true;
}

bool Converter::VisitCastExpr(clang::CastExpr *expr) {
  bool forwards = expr->getCastKind() == clang::CK_ConstructorConversion ||
                  expr->getCastKind() == clang::CK_UserDefinedConversion ||
                  (expr->getCastKind() == clang::CK_NoOp && expr->isPRValue() &&
                   expr->getSubExpr()->isPRValue());
  if (forwards && ForwardsStorage(expr, expr->getSubExpr())) {
    Convert(expr->getSubExpr());
    return false;
  }
  return true;
}

bool Converter::VisitImplicitCastExpr(clang::ImplicitCastExpr *expr) {
  auto *sub_expr = expr->getSubExpr();
  auto type = expr->getType();
  switch (expr->getCastKind()) {
  case clang::CastKind::CK_LValueToRValue: {
    PushExprKind push(*this, ExprKind::RValue);
    Convert(sub_expr);
    // The value may have been copied out already.
    if (!isFresh()) {
      SetValueFreshness(type);
    }
    break;
  }
  case clang::CastKind::CK_ArrayToPointerDecay: {
    // __va_list_tag [1] decays to __va_list_tag *. Just pass through by value
    if (IsVaListType(sub_expr->getType())) {
      Convert(sub_expr);
      break;
    }
    bool dest_pointee_const = type->getPointeeType().isConstQualified();
    {
      PushExprKind push(*this, ExprKind::LValue);
      Convert(sub_expr);
    }
    if (IsStringLiteralExpr(sub_expr)) {
      StrCat(".as_ptr()");
      if (!dest_pointee_const) {
        StrCat(".cast_mut()");
      }
    } else {
      StrCat(dest_pointee_const ? ".as_ptr()" : ".as_mut_ptr()");
    }
    MarkFresh();
    break;
  }
  case clang::CastKind::CK_BitCast: {
    PushParen paren(*this);
    Convert(sub_expr);
    ConvertCast(type);
    MarkFresh();
    break;
  }
  case clang::CastKind::CK_NoOp: {
    const char *suffix = nullptr;
    bool type_changed = false;
    if (type->isPointerType() && sub_expr->getType()->isPointerType()) {
      suffix = GetConstCastSuffix(type->getPointeeType(),
                                  sub_expr->getType()->getPointeeType());
      type_changed = !suffix && !IsCastRedundantInRust(sub_expr, type);
    }
    if (type_changed) {
      PushParen paren(*this);
      Convert(sub_expr);
      ConvertCast(type);
      MarkFresh();
    } else {
      {
        PushParen paren(*this, suffix);
        Convert(sub_expr);
      }
      if (suffix) {
        EmitFresh(suffix);
      }
    }
    break;
  }
  case clang::CastKind::CK_FunctionToPointerDecay:
  case clang::CastKind::CK_BuiltinFnToFnPtr: {
    PushExprKind push(*this, ExprKind::AddrOf, !isCallee());
    Convert(sub_expr);
    break;
  }
  case clang::CastKind::CK_ConstructorConversion:
  case clang::CastKind::CK_DerivedToBase:
  case clang::CastKind::CK_UncheckedDerivedToBase:
    Convert(sub_expr);
    break;
  case clang::CastKind::CK_IntegralToBoolean:
  case clang::CastKind::CK_FloatingToBoolean:
    ConvertIntegralToBooleanCast(expr);
    break;
  case clang::CastKind::CK_PointerToBoolean:
  case clang::CastKind::CK_MemberPointerToBoolean:
    StrCat(token::kNot);
    ConvertEqualsNullPtr(sub_expr);
    break;
  case clang::CastKind::CK_NullToPointer:
    EmitFresh(GetDefaultAsString(type));
    break;
  case clang::CastKind::CK_NullToMemberPointer:
    EmitFresh(GetUnboxedDefaultAsString(type));
    break;
  case clang::CastKind::CK_BaseToDerivedMemberPointer:
  case clang::CastKind::CK_DerivedToBaseMemberPointer:
    llvm::report_fatal_error(
        "conversions of pointers to members between classes are not "
        "supported");
  default:
    // Before clang 24, a case value is a literal in a ConstantExpr.
    auto *value = sub_expr;
    if (auto *constant = clang::dyn_cast<clang::ConstantExpr>(value)) {
      value = constant->getSubExpr();
    }
    if (auto *literal = clang::dyn_cast<clang::IntegerLiteral>(value)) {
      EmitFresh(getIntegerLiteral(literal, true, &type));
      break;
    }
    // Skip cast if source and target map to the same Rust type.
    if (IsCastRedundantInRust(sub_expr, type)) {
      Convert(sub_expr);
      break;
    }
    if (type->isEnumeralType() && !sub_expr->getType()->isEnumeralType()) {
      ConvertIntegerToEnumeralCast(expr, sub_expr);
      break;
    }
    {
      PushParen outer(*this);
      {
        // as binds tighter than binary operators.
        PushParen inner(*this, clang::isa<clang::BinaryOperator>(sub_expr) ||
                                   Mapper::Contains(ctx_, sub_expr));
        Convert(sub_expr);
      }
      ConvertCast(type, sub_expr->getType());
    }
    MarkFresh();
  }
  return false;
}

bool Converter::VisitExplicitCastExpr(clang::ExplicitCastExpr *expr) {
  auto type = expr->getTypeAsWritten();
  auto *sub_expr = expr->getSubExpr();
  if (type->isVoidType()) {
    if (!sub_expr->HasSideEffects(ctx_)) {
      EmitFresh(isVoid() ? "" : "()");
      return false;
    }

    StrCat(token::kRef);
    PushParen paren(*this);
    PushExprKind push(*this, ExprKind::Void);
    Convert(sub_expr);
    return false;
  }

  // A cast to a reference type only rebinds the operand, it converts nothing
  if (type->isReferenceType()) {
    if (auto to = type.getNonReferenceType();
        !isAddrOf() && sub_expr->isLValue() && !to.isConstQualified() &&
        sub_expr->getType().isConstQualified() &&
        ctx_.hasSameUnqualifiedType(to, sub_expr->getType())) {
      std::string object;
      {
        ScopedValue no_autoref(autoref_mut_, std::nullopt);
        object = ToString(sub_expr);
      }
      EmitDeref(std::format("(&raw const {}).cast_mut()", object), to);
      return false;
    }

    const char *suffix = isAddrOf()
                             ? GetConstCastSuffix(type.getNonReferenceType(),
                                                  sub_expr->getType())
                             : nullptr;
    {
      PushParen paren(*this, suffix);
      Convert(sub_expr);
    }
    if (suffix) {
      EmitFresh(suffix);
    }
    return false;
  }

  if (type->isEnumeralType() && !sub_expr->getType()->isEnumeralType()) {
    ConvertIntegerToEnumeralCast(expr, sub_expr);
    return false;
  }

  switch (expr->getCastKind()) {
  case clang::CastKind::CK_ReinterpretMemberPointer:
    Convert(sub_expr);
    return false;
  case clang::CastKind::CK_BaseToDerivedMemberPointer:
  case clang::CastKind::CK_DerivedToBaseMemberPointer:
    llvm::report_fatal_error(
        "conversions of pointers to members between classes are not "
        "supported");
  default:
    break;
  }

  switch (expr->getStmtClass()) {
  case clang::Stmt::CXXFunctionalCastExprClass:
    Convert(sub_expr, type);
    return false;
  case clang::Stmt::CXXReinterpretCastExprClass:
  case clang::Stmt::CXXStaticCastExprClass:
  case clang::Stmt::CStyleCastExprClass:
    if (expr->getType() == sub_expr->getType() ||
        (expr->getCastKind() == clang::CK_NoOp && type->isRecordType())) {
      return Convert(sub_expr);
    }
    if (type->isFunctionPointerType() ||
        sub_expr->getType()->isFunctionPointerType()) {
      ConvertFunctionPointerTransmute(sub_expr, type);
      return false;
    }
    if (type->isBooleanType() && sub_expr->getType()->isIntegerType() &&
        !sub_expr->getType()->isBooleanType()) {
      PushParen paren(*this);
      Convert(sub_expr);
      StrCat(token::kDiff, token::kZero);
      return false;
    }
    {
      PushParen paren(*this);
      {
        PushParen inner(*this, Mapper::Contains(ctx_, sub_expr));
        Convert(sub_expr);
      }
      if (auto *unary_oper = clang::dyn_cast<clang::UnaryOperator>(sub_expr);
          unary_oper && unary_oper->getOpcode() == clang::UO_AddrOf &&
          clang::isa<clang::ArraySubscriptExpr, clang::CXXOperatorCallExpr>(
              unary_oper->getSubExpr())) {
        ConvertCast(sub_expr->getType());
      }
      ConvertCast(type, sub_expr->getType());
    }
    return false;
  default:
    Convert(sub_expr);
    return false;
  }
}

bool Converter::VisitCXXRewrittenBinaryOperator(
    clang::CXXRewrittenBinaryOperator *expr) {
  if (Mapper::Contains(ctx_, expr)) {
    auto decomposed = expr->getDecomposedForm();
    clang::Expr *args[] = {const_cast<clang::Expr *>(decomposed.LHS),
                           const_cast<clang::Expr *>(decomposed.RHS)};
    StrCat(GetMappedAsString(expr, args, 2, nullptr));
    return false;
  }
  Convert(expr->getSemanticForm());
  return false;
}

bool Converter::VisitBinaryOperator(clang::BinaryOperator *expr) {
  if (expr->isPtrMemOp()) {
    ConvertMemberPtrAccess(expr);
    return false;
  }

  if (expr->isAssignmentOp() && isAddrOf()) {
    ConvertAssignmentRef(expr);
    return false;
  }
  if (expr->isAssignmentOp() && isLValue()) {
    EmitPointee(std::format("({})", ConvertFreshPointer(expr)), expr->getType(),
                /*fresh=*/true);
    return false;
  }

  if (expr->isAssignmentOp()) {
    switch (GetAssignmentOrder(expr)) {
    case AssignmentOrder::Usual:
      break;
    case AssignmentOrder::RhsFirst:
      ConvertAssignmentRhsFirst(
          clang::cast<clang::CompoundAssignOperator>(expr));
      return false;
    case AssignmentOrder::Once:
      ConvertAssignmentOnce(expr);
      return false;
    }
  }

  if (expr->getOpcode() == clang::BO_Cmp) {
    auto *category = ctx_.CompCategories.lookupInfoForType(expr->getType());
    assert(category && "built-in <=> gives a comparison category");
    EmitFresh(std::format(
        "{}::from(std::cmp::{}(&({}), &({})))",
        GetUnboxedTypeAsString(expr->getType()),
        category->isPartial() ? "PartialOrd::partial_cmp" : "Ord::cmp",
        ConvertRValue(expr->getLHS()), ConvertRValue(expr->getRHS())));
    return false;
  }
  bool needs_cast = (expr->isComparisonOp() || expr->isLogicalOp()) &&
                    expr->getType()->isIntegerType() &&
                    !expr->getType()->isBooleanType();
  PushParen outer(*this, needs_cast);
  {
    PushParen inner(*this, needs_cast);
    ConvertBinaryOperator(expr);
  }
  if (needs_cast) {
    ConvertCast(expr->getType());
  }
  return false;
}

void Converter::ConvertAssignmentRef(clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto *rhs = expr->getRHS();
  auto value = ConvertFreshRValue(rhs);
  std::string ptr;
  {
    PushExprKind push(*this, ExprKind::RValue);
    ptr = ConvertPointerReceiver(
        lhs, GetUnsafeTypeAsString(ctx_.getPointerType(lhs->getType())), {});
  }
  auto left = NewTempName();
  auto right = NewTempName();
  auto assignment = std::format("{}.write({})", left, right);
  if (auto *compound = clang::dyn_cast<clang::CompoundAssignOperator>(expr)) {
    assignment =
        AssignPtrExpr(left, lhs->getType(), [&](std::string_view read) {
          return ConvertCompoundAssignValue(compound, read, right);
        });
  }
  // Evaluate the right operand before finding the place to write. Keep both
  // results in Rust bindings, then return the same place after the write.
  StrCat(
      std::format("match ({{ {0} }}, {1}) {{ ({2}, {3}) => {{ {4}; {3} }} }}",
                  value, ptr, right, left, assignment));
  MarkFresh();
}

Converter::AssignmentOrder
Converter::GetAssignmentOrder(clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto *compound = clang::dyn_cast<clang::CompoundAssignOperator>(expr);
  // Translated to `lhs = lhs op rhs`, which reads lhs before rhs.
  bool reads_lhs_first =
      compound && (IsUnsignedArithOp(expr) || lhs->getType()->isPointerType() ||
                   IsComputedInOtherType(compound));

  // The left operand is evaluated again to read it, or for its value after
  // the assignment. Only the latter happens after the object is written, and
  // may then designate another object.
  auto pointed_to = [this](const clang::VarDecl *var) {
    return MayBePointedTo(var);
  };

  bool evaluated_again = reads_lhs_first || !isVoid();
  if ((evaluated_again && MayHaveSideEffects(ctx_, lhs)) ||
      (!isVoid() && WriteMayMovePlace(ctx_, lhs, pointed_to))) {
    return AssignmentOrder::Once;
  }

  if (reads_lhs_first && MayChangePlace(expr->getRHS(), lhs)) {
    return AssignmentOrder::RhsFirst;
  }
  return AssignmentOrder::Usual;
}

void Converter::ConvertAssignmentRhsFirst(clang::CompoundAssignOperator *expr) {
  auto *lhs = expr->getLHS();

  PushBrace brace(*this);
  auto right = NewTempName();
  StrCat(keyword::kLet, right, token::kAssign,
         ConvertFreshRValue(expr->getRHS()), token::kSemiColon);

  // The value of lhs, if used, is read in the same block.
  auto value = ConvertCompoundAssignValue(expr, {}, right);
  {
    PushExprKind push(*this, ExprKind::Void);
    EmitCompoundSetOrAssign(lhs, /*rhs=*/nullptr, value);
  }
  if (!isVoid()) {
    StrCat(token::kSemiColon, ConvertFreshRValue(lhs));
  }
}

void Converter::ConvertAssignmentOnce(clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto *rhs = expr->getRHS();
  auto *compound = clang::dyn_cast<clang::CompoundAssignOperator>(expr);
  auto value = compound ? ConvertFreshRValue(rhs)
                        : ConvertFreshRValue(rhs, lhs->getType());

  bool borrow = CanBorrowPlace(lhs);
  std::string place;
  if (borrow) {
    place = std::format("&mut ({})", ConvertLValue(lhs));
  } else {
    // A pointer stored in a place is borrowed, unless the borrows made to find
    // the place may be of the object. A pointer moved out of a block ends them.
    ScopedValue scope(borrows_, false);
    auto ptr = ConvertPointer(lhs);
    if (isFresh() || (borrows_ && MayBorrowWrittenObject(lhs))) {
      place = std::format("{{ {} }}", MakeFresh(std::move(ptr)));
    } else {
      place = std::format("&({})", ptr);
    }
  }

  auto right = NewTempName();
  auto left = NewTempName();
  auto object = std::format("(*{})", left);
  auto body = std::format(
      "{} = {};", object,
      compound ? ConvertCompoundAssignValue(compound, object, right) : right);
  if (!isVoid() && TypeIsCopyable(lhs->getType())) {
    body += object;
  } else if (!isVoid()) {
    body += std::format("{}.clone()", object);
  }

  if (borrow) {
    StrCat(std::format("match ({{ {} }}, {}) {{ ({}, {}) => {{ {} }} }}", value,
                       place, right, left, body));
  } else {
    StrCat(std::format(
        "match ({{ {} }}, {}) {{ ({}, {}) => {}.with_mut(|{}| {{ {} }}) }}",
        value, place, right, left, left, left, body));
  }

  MarkFresh();
}

bool Converter::MayBePointedTo(const clang::VarDecl *var) {
  if (!boxed_vars_) {
    boxed_vars_ = std::make_shared<BoxedVars>(ctx_);
  }
  return boxed_vars_->contains(var);
}

bool Converter::MayChangePlace(const clang::Expr *expr,
                               const clang::Expr *lhs) {
  auto pointed_to = [this](const clang::VarDecl *var) {
    return MayBePointedTo(var);
  };
  return MayWriteToPlace(ctx_, expr, lhs, pointed_to);
}

bool Converter::MayBorrowWrittenObject(const clang::Expr *lhs) {
  auto pointed_to = [this](const clang::VarDecl *var) {
    return MayBePointedTo(var);
  };
  auto borrowed = [this](const clang::VarDecl *var) {
    return IsBorrowedWhileWriting(var);
  };

  return WriteMayMovePlace(ctx_, lhs, pointed_to, borrowed);
}

void Converter::EmitCompoundSetOrAssign(clang::Expr *lhs,
                                        [[maybe_unused]] clang::Expr *rhs,
                                        std::string_view value) {
  PushBrace brace(*this, !isVoid());
  StrCat(ConvertLValue(lhs), token::kAssign, value);
  if (!isVoid()) {
    StrCat(token::kSemiColon, ConvertRValue(lhs));
  }
}

void Converter::ConvertBinaryOperator(clang::BinaryOperator *expr) {
  auto type = expr->getType();
  auto *lhs = expr->getLHS();
  auto *rhs = expr->getRHS();
  auto lhs_type = lhs->getType();
  auto rhs_type = rhs->getType();
  std::string_view opcode_as_string = expr->getOpcodeStr();

  if (auto *cmpd_assign_op =
          llvm::dyn_cast<clang::CompoundAssignOperator>(expr);
      cmpd_assign_op && IsComputedInOtherType(cmpd_assign_op)) {
    EmitCompoundSetOrAssign(lhs, rhs,
                            ConvertCompoundAssignValue(cmpd_assign_op));
  } else if (expr->isCommaOp()) {
    std::string effect;
    {
      PushExprKind push(*this, ExprKind::Void);
      effect = ToString(lhs);
    }

    // A block evaluates to a value, so the object that the right operand
    // designates is reached through a new pointer to it.
    if (isLValue() && !isRValue()) {
      EmitPointee(
          std::format("({{ {}; {} }})", effect, MakeFresh(ConvertPointer(rhs))),
          rhs->getType(), /*fresh=*/true);
      return;
    }

    if (ForwardsStorage(expr, rhs)) {
      in_place_.object_tail = nullptr;
    }
    PushBrace brace(*this);
    StrCat(effect, token::kSemiColon);
    if (isRValue()) {
      StrCat(ConvertFreshRValue(rhs));
    } else if (isAddrOf()) {
      StrCat(MakeFresh(ToString(rhs)));
    } else {
      Convert(rhs);
    }
  } else if (IsUnsignedArithOp(expr)) {
    bool compound = expr->isCompoundAssignmentOp();
    PushBrace brace(*this, compound && !isVoid());
    if (compound) {
      StrCat(ConvertLValue(lhs), token::kAssign);
    }
    {
      PushParen paren(*this);
      ConvertUnsignedArithOperand(lhs, type);
    }
    ConvertUnsignedArithBinaryOperator(expr, rhs);
    if (!compound) {
      MarkFresh();
    } else if (!isVoid()) {
      StrCat(token::kSemiColon, ConvertRValue(lhs));
    }
  } else if (expr->isAssignmentOp()) {
    if (expr->isCompoundAssignmentOp() && lhs_type->isPointerType() &&
        rhs_type->isIntegralOrEnumerationType()) {
      PushBrace brace(*this, !isVoid());
      Convert(lhs);
      StrCat(token::kAssign);
      {
        PushParen paren(*this);
        ConvertUnsignedArithOperand(lhs, type);
      }
      ConvertUnsignedArithBinaryOperator(expr, rhs);
      if (!isVoid()) {
        StrCat(token::kSemiColon, ConvertRValue(lhs));
      }
    } else {
      ConvertAssignment(lhs, rhs, opcode_as_string);
    }
  } else if (IsComparisonWithNullOp(expr)) {
    if (expr->getOpcode() == clang::BO_EQ) {
      ConvertEqualsNullPtr(lhs);
    } else {
      StrCat(token::kNot);
      PushParen paren(*this);
      ConvertEqualsNullPtr(lhs);
    }
  } else if (expr->isAdditiveOp() && type->isPointerType()) {
    auto [base, idx] = lhs_type->isPointerType() ? std::make_tuple(lhs, rhs)
                                                 : std::make_tuple(rhs, lhs);
    ConvertPointerOffset(base, idx, expr->getOpcode() == clang::BO_Add);
  } else if (expr->isAdditiveOp() && lhs_type->isPointerType() &&
             rhs_type->isPointerType()) {
    {
      PushParen outer(*this);
      {
        PushParen inner(*this);
        Convert(lhs);
        StrCat(keyword::kAs, "usize", token::kMinus);
        Convert(rhs);
        StrCat(keyword::kAs, "usize");
      }
      StrCat(token::kDiv);
      auto pointee_type_as_string = ConvertPointeeType(lhs_type);
      auto size_of_as_string =
          std::format("::std::mem::size_of::<{}>()", pointee_type_as_string);
      StrCat(size_of_as_string);
    }
    ConvertCast(type);
    MarkFresh();
  } else if (expr->isLogicalOp()) {
    {
      PushParen paren(*this);
      ConvertBoolOperand(lhs);
    }
    StrCat(opcode_as_string);
    {
      PushParen paren(*this);
      ConvertBoolOperand(rhs);
    }
    MarkFresh();
  } else {
    ConvertGenericBinaryOperator(expr);
  }
}

std::string
Converter::ConvertCompoundAssignValue(clang::CompoundAssignOperator *expr,
                                      std::string_view lhs_value,
                                      std::string_view rhs_value) {
  auto *lhs = expr->getLHS();
  auto computation_result_type = expr->getComputationResultType();
  if (lhs->getType()->isPointerType()) {
    return std::format(
        "({}).offset({}({} as isize))",
        lhs_value.empty() ? ConvertRValue(lhs) : std::string(lhs_value),
        expr->getOpcode() == clang::BO_SubAssign ? "-" : "", rhs_value);
  }

  // The left operand is converted to the type of the computation, and its
  // result back, unless they are the same.
  bool cast = GetUnsafeTypeAsString(lhs->getType()) !=
              GetUnsafeTypeAsString(computation_result_type);
  // The value is assigned, so it needs no parentheses unless it is cast.
  bool is_bool = lhs->getType()->isBooleanType();
  Buffer buf(*this);
  {
    PushParen outer(*this, cast || is_bool);
    {
      PushParen inner(*this, cast);
      StrCat(lhs_value.empty() ? ConvertRValue(lhs) : lhs_value);
      if (cast) {
        ConvertCast(computation_result_type, lhs->getType());
      }
    }
    if (IsUnsignedArithOp(expr)) {
      ConvertUnsignedArithBinaryOperator(expr, expr->getRHS(), rhs_value);
    } else {
      std::string_view op = expr->getOpcodeStr();
      op.remove_suffix(1); // remove '=' from operator
      StrCat(op);
      if (rhs_value.empty()) {
        Convert(expr->getRHS(), computation_result_type);
      } else {
        StrCat(ConvertScalarCast(std::string(rhs_value),
                                 expr->getRHS()->getType(),
                                 computation_result_type));
      }
    }
  }
  if (is_bool) {
    StrCat(token::kDiff,
           computation_result_type->isFloatingType() ? "0.0" : "0");
  } else if (cast) {
    ConvertCast(lhs->getType());
  }
  return std::move(buf).str();
}

void Converter::ConvertGenericBinaryOperator(clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto *rhs = expr->getRHS();

  PushParen outer(*this);
  {
    PushParen lhs_paren(*this);
    Convert(lhs, GetOperandImplicitConversionTarget(ctx_, expr, lhs, rhs));
  }

  StrCat(expr->getOpcodeStr());

  {
    PushParen rhs_paren(*this);
    Convert(rhs, GetOperandImplicitConversionTarget(ctx_, expr, rhs, lhs));
  }
  MarkFresh();
}

bool Converter::IsReferenceType(const clang::Expr *expr) const {
  const auto *e =
      IgnoreTransparentStdCall(ctx_, expr->IgnoreCasts())->IgnoreCasts();
  if (const auto *comma =
          clang::dyn_cast<clang::BinaryOperator>(e->IgnoreParens());
      comma && comma->isCommaOp()) {
    return IsReferenceType(comma->getRHS());
  }
  if (const auto *call = clang::dyn_cast<clang::CallExpr>(e)) {
    return !clang::isa<clang::CXXOperatorCallExpr>(call) &&
           GetReturnTypeOfFunction(call)->isReferenceType();
  }
  if (const auto *decl_ref = clang::dyn_cast<clang::DeclRefExpr>(e)) {
    if (auto *var = clang::dyn_cast<clang::VarDecl>(decl_ref->getDecl());
        var && IsAliasOfInit(ctx_, var)) {
      return IsReferenceType(var->getInit());
    }
    return GetDeclRefType(curr_function_, decl_ref, decl_ref->getDecl())
        ->isReferenceType();
  }
  if (const auto *member = clang::dyn_cast<clang::MemberExpr>(e)) {
    return member->getMemberDecl()->getType()->isReferenceType();
  }
  return false;
}

bool Converter::ConvertIncAndDec(clang::UnaryOperator *expr) {
  const char *method = GetIncDecMethod(expr->getOpcode());
  if (!method) {
    return false;
  }
  if (expr->isPrefix() && isAddrOf()) {
    auto ptr = ConvertFreshObject(expr->getSubExpr());
    auto name = NewTempName();
    StrCat(std::format("{{ let {0} = {1}; (*{0}).{2}(); {0} }}", name, ptr,
                       method));
    MarkFresh();
    return true;
  }
  bool deref_prefix = expr->isPrefix() && !isVoid();
  PushParen paren(*this, deref_prefix);
  if (deref_prefix) {
    StrCat(token::kStar);
  }
  {
    PushExprKind push(*this, ExprKind::LValue);
    Convert(expr->getSubExpr());
  }
  StrCat(std::format(".{}()", method));
  MarkFresh();
  return true;
}

bool Converter::VisitUnaryOperator(clang::UnaryOperator *expr) {
  if (auto str = GetMappedAsString(expr); !str.empty()) {
    EmitFresh(str);
    return false;
  }

  if (ConvertIncAndDec(expr)) {
    return false;
  }

  auto opcode = expr->getOpcode();
  auto *sub_expr = expr->getSubExpr();
  switch (opcode) {
  case clang::UO_Extension:
  case clang::UO_Plus:
    Convert(sub_expr);
    break;
  case clang::UO_AddrOf: {
    if (expr->getType()->isMemberPointerType()) {
      ConvertMemberPtr(expr);
      break;
    }
    if (isCallee() && expr->getType()->isFunctionPointerType()) {
      Convert(sub_expr);
      break;
    }
    PushParen paren(*this);
    ConvertAddrOf(sub_expr, expr->getType());
    break;
  }
  case clang::UO_Deref:
    ConvertDeref(sub_expr);
    break;
  case clang::UO_Not:
    StrCat(token::kNot);
    Convert(sub_expr);
    MarkFresh();
    break;
  case clang::UO_LNot: {
    bool needs_int_cast =
        expr->getType()->isIntegerType() && !expr->getType()->isBooleanType();
    PushParen paren_cast(*this, needs_int_cast);
    StrCat(token::kNot);
    {
      PushParen paren_operand(*this);
      ConvertBoolOperand(sub_expr);
    }
    if (needs_int_cast) {
      ConvertCast(expr->getType());
    }
    MarkFresh();
    break;
  }
  case clang::UO_Minus:
    if (auto *literal = clang::dyn_cast<clang::IntegerLiteral>(sub_expr)) {
      if (sub_expr->getType()->isUnsignedIntegerType()) {
        StrCat(std::format("(-{}_i{} as {})", getIntegerLiteral(literal, false),
                           ctx_.getTypeSize(expr->getType()),
                           GetUnsafeTypeAsString(expr->getType())));
      } else {
        StrCat(token::kMinus, getIntegerLiteral(literal, true));
      }
      MarkFresh();
      break;
    }
    if (expr->getType()->isUnsignedIntegerType()) {
      {
        PushParen paren(*this);
        Convert(sub_expr);
      }
      EmitFresh(".wrapping_neg()");
      break;
    }
    [[fallthrough]];
  default:
    StrCat(expr->getOpcodeStr(opcode));
    Convert(sub_expr);
    MarkFresh();
  }
  return false;
}

bool Converter::VisitStmtExpr(clang::StmtExpr *expr) {
  auto *body = expr->getSubStmt();
  PushBrace brace(*this);
  for (auto *s : body->body()) {
    // The last expression is the value of the block, so it has no semicolon.
    auto *tail = clang::dyn_cast<clang::Expr>(s);
    if (tail && s == body->body_back()) {
      Convert(tail);
    } else {
      Convert(s);
    }
  }
  MarkFresh();
  return false;
}

bool Converter::ConvertLValueConditional(clang::ConditionalOperator *expr) {
  if (expr->isXValue() && (isRValue() || isLValue()) && !isFreshRValue()) {
    EmitDeref(ConvertPointer(expr), expr->getType());
    return true;
  }
  if (!expr->isGLValue() || expr->getType()->isFunctionType()) {
    return false;
  }
  // `&(c ? a : b)` -> `c ? &a : &b`
  if (isAddrOf() && expr->isXValue()) {
    auto type = ToString(ctx_.getPointerType(expr->getType()));
    auto branch = [&](clang::Expr *arg) {
      PushBrace brace(*this);
      StrCat(ConvertPointerReceiver(arg, type, {}));
    };
    StrCat(keyword::kIf);
    ConvertIfCondition(expr->getCond());
    branch(expr->getTrueExpr());
    StrCat(keyword::kElse);
    branch(expr->getFalseExpr());
    MarkFresh();
    return true;
  }
  if (!expr->isLValue()) {
    return false;
  }
  if (isAddrOf()) {
    Convert(MakeConditionalAddrOf(ctx_, expr));
    return true;
  }
  // `(c ? a : b) = v` -> `*(c ? &a : &b) = v`
  if (isLValue()) {
    Convert(clang::UnaryOperator::Create(
        ctx_, MakeConditionalAddrOf(ctx_, expr), clang::UO_Deref,
        expr->getType(), clang::VK_LValue, clang::OK_Ordinary,
        expr->getExprLoc(), false, clang::FPOptionsOverride()));
    return true;
  }
  return false;
}

bool Converter::VisitConditionalOperator(clang::ConditionalOperator *expr) {
  if (in_place_.expr == expr) {
    ConvertConditionalIntoStorage(expr);
    return false;
  }
  if (ConvertLValueConditional(expr)) {
    return false;
  }
  auto branch = [&](clang::Expr *branch_expr) {
    PushBrace brace(*this);
    ConvertConditionalBranch(branch_expr, expr->getType());
    if (expr->getType()->isVoidType()) {
      StrCat(token::kSemiColon);
    }
  };
  StrCat(keyword::kIf);
  ConvertIfCondition(expr->getCond());
  branch(expr->getTrueExpr());
  StrCat(keyword::kElse);
  branch(expr->getFalseExpr());
  return false;
}

void Converter::ConvertConditionalBranch(clang::Expr *expr,
                                         clang::QualType type) {
  Convert(expr, type);
}

std::string Converter::ConvertDeclRef(clang::Expr *expr,
                                      clang::ValueDecl *decl) {
  if (isAddrOf()) {
    clang::Expr *addrof_op = ToAddrOf(ctx_, expr);
    if (auto str = GetMappedAsString(addrof_op); !str.empty()) {
      return str;
    }
  }

  if (ShouldReplaceWithMappedBody(decl)) {
    if (auto str = GetMappedAsString(expr); !str.empty()) {
      if (RuleRegistry::ReturnsReference(expr) && !isAddrOf() &&
          !Mapper::IsRefExpr(ctx_, expr)) {
        return std::format("({}{})", GetPointerDerefPrefix(expr->getType()),
                           str);
      }
      return str;
    }
  }

  if (auto *function = decl->getAsFunction()) {
    if (auto method = clang::dyn_cast<clang::CXXMethodDecl>(function)) {
      if (method->isStatic()) {
        return GetFunctionRefName(method);
      }
      if (method->isExplicitObjectMemberFunction()) {
        return std::format("{}::{}", GetUFCSName(method),
                           GetMethodName(method));
      }
    }
    return GetNamedDeclAsString(function->getCanonicalDecl());
  }

  if (auto enum_constant = clang::dyn_cast<clang::EnumConstantDecl>(decl)) {
    auto name = EnumeratorName(enum_constant);
    if (!expr->getType()->isEnumeralType()) {
      return std::format("({} as i32)", name);
    }
    return name;
  }

  if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
      var && IsGlobalVar(var) && LazyStaticInit()) {
    return std::format("(*std::cell::LazyCell::force_mut(&mut *&raw mut {}))",
                       GetNamedDeclAsString(decl));
  }

  return GetNamedDeclAsString(decl);
}

bool Converter::VisitDeclRefExpr(clang::DeclRefExpr *expr) {
  if (auto param =
          clang::dyn_cast<clang::TemplateParamObjectDecl>(expr->getDecl());
      param && AsLambdaClass(param->getType())) {
    EmitFresh(GetDefaultAsString(param->getType()));
    return false;
  }

  if (auto init = AsLambdaUncapturedConstant(curr_function_, expr)) {
    ScopedValue constant(
        constant_evaluated_,
        HasConstantEvaluatedInit(ctx_,
                                 clang::cast<clang::VarDecl>(expr->getDecl())));
    PushParen paren(*this);
    Convert(init);
    return false;
  }

  if (auto *binding = clang::dyn_cast<clang::BindingDecl>(expr->getDecl())) {
    Convert(binding->getBinding());
    return false;
  }

  if (auto var = clang::dyn_cast<clang::VarDecl>(expr->getDecl());
      var && IsAliasOfInit(ctx_, var)) {
    Convert(var->getInit());
    return false;
  }
  ConvertDeclRefValue(expr, expr->getDecl());
  return false;
}

void Converter::ConvertDeclRefValue(clang::Expr *expr, clang::ValueDecl *decl) {
  auto str = ConvertDeclRef(expr, decl);
  auto type = GetDeclRefType(curr_function_, expr, decl);

  if (type->getAs<clang::ReferenceType>() && !isAddrOf()) {
    EmitDeref(std::move(str), type.getNonReferenceType());
    SetValueFreshness(expr->getType());
    return;
  }

  if (auto *fn_decl = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    if (isAddrOf()) {
      ConvertFunctionToFunctionPointer(fn_decl);
      return;
    }
    EmitFresh(str);
    return;
  }

  if (!type->getAs<clang::ReferenceType>() && isAddrOf()) {
    StrCat(token::kRef, type.isConstQualified() ? "" : keyword_mut_, str);
    MarkFresh();
    return;
  }

  StrCat(str);
  SetValueFreshness(expr->getType());
}

bool Converter::VisitParenExpr(clang::ParenExpr *expr) {
  if (ForwardsStorage(expr, expr->getSubExpr())) {
    Convert(expr->getSubExpr());
    return false;
  }
  if (auto *bin = clang::dyn_cast<clang::BinaryOperator>(expr->getSubExpr());
      bin && (bin->isCommaOp() || (bin->isAssignmentOp() && isVoid()))) {
    Convert(expr->getSubExpr());
    return false;
  }

  {
    PushParen inner(*this);
    Convert(expr->getSubExpr());
  }

  return false;
}

bool Converter::ConvertCXXOperatorCallExpr(clang::CXXOperatorCallExpr *expr) {
  switch (expr->getOperator()) {
  case clang::OverloadedOperatorKind::OO_Equal:
    ConvertAssignment(expr->getArg(0), expr->getArg(1), "=");
    break;
  case clang::OverloadedOperatorKind::OO_Star: {
    PushParen paren(*this);
    StrCat(token::kStar);
    Convert(expr->getArg(0));
    break;
  }
  case clang::OverloadedOperatorKind::OO_Arrow:
    Convert(expr->getArg(0));
    break;
  case clang::OverloadedOperatorKind::OO_Subscript: {
    auto *base = expr->getArg(0);
    auto *idx = expr->getArg(1);

    // A pointer to the element is a reference to it.
    std::optional<PushExprKind> place;
    if (isAddrOf()) {
      StrCat(token::kRef,
             expr->getType().isConstQualified() ? "" : keyword_mut_);
      place.emplace(*this, ExprKind::LValue);
    }

    // Rust borrows the container before computing the index, so an index that
    // reads the container, or that has side effects through anything the
    // container is reached through, is computed beforehand.
    const clang::ValueDecl *container = nullptr;
    if (!idx->HasSideEffects(ctx_)) {
      auto *inner = base->IgnoreParenImpCasts();
      if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(inner)) {
        container = ref->getDecl();
      } else if (auto *member = clang::dyn_cast<clang::MemberExpr>(inner)) {
        container = member->getMemberDecl();
      }
    }

    if (container ? GetAllVars(idx).contains(container)
                  : ReferToCommonVar(idx, base)) {
      std::string idx_str;
      {
        ScopedValue no_autoref(autoref_mut_, std::nullopt);
        idx_str = ConvertRValue(idx);
      }

      PushParen paren(*this);
      StrCat(token::kStar);
      PushBrace brace(*this);
      StrCat("let __idx =", idx_str);
      if (Mapper::Map(*this, idx->getType()) != "usize") {
        StrCat(keyword::kAs, "usize");
      }
      StrCat(token::kSemiColon, IsMutatingCall(expr) ? "&mut" : "&");

      ScopedValue autoref(autoref_mut_, IsMutatingCall(expr));
      Convert(base->IgnoreImpCasts());
      StrCat("[__idx]");
      SetValueFreshness(expr->getType());
      break;
    }

    ScopedValue autoref(autoref_mut_, IsMutatingCall(expr));
    ConvertArraySubscript(base, idx, expr->getType());
    break;
  }
  case clang::OverloadedOperatorKind::OO_LessLess:
    if (IsCallToOstream(expr)) {
      ConvertCallToOstream(expr);
      return false;
    }
    break;
  case clang::OverloadedOperatorKind::OO_Call:
    ConvertGenericCallExpr(expr);
    break;
  case clang::OverloadedOperatorKind::OO_Less:
    if (auto callee = expr->getDirectCallee()) {
      if (clang::isa<clang::CXXMethodDecl>(callee)) {
        Convert(expr->getArg(0));
        if (callee->isUserProvided()) {
          StrCat(token::kDot, GetOverloadedOperator(callee));
          PushParen paren(*this);
          StrCat(ConvertPointer(expr->getArg(1)));
        } else {
          StrCat(token::kLt);
          Convert(expr->getArg(1));
        }
      } else {
        StrCat(GetOverloadedOperator(callee));
        PushParen paren(*this);
        StrCat(ConvertFreshPointer(expr->getArg(0)), token::kComma,
               ConvertFreshPointer(expr->getArg(1)));
      }
    }
    MarkFresh();
    break;
  default:
    // FIXME: improve error handling
    llvm::errs() << "unsupported CXXOperatorCallExpr: "
                 << clang::getOperatorSpelling(expr->getOperator()) << '\n';
    assert(0);
  }
  return false;
}

bool Converter::VisitMemberExpr(clang::MemberExpr *expr) {
  auto *member = expr->getMemberDecl();
  if (!member->isCXXInstanceMember()) {
    ConvertDeclRefValue(expr, member);
    return false;
  }

  if (auto field = clang::dyn_cast<clang::FieldDecl>(member);
      field && AsLambdaCapture(field)) {
    ConvertDeclRefValue(expr, member);
    return false;
  }

  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(member);
      method && IsMethodOnPtr(method) && !Mapper::Contains(ctx_, expr)) {
    SetUFCSReceiver(expr->getBase(), expr->isArrow(), method);
    StrCat(GetUFCSName(method), token::kDoubleColon, GetMethodName(method));
    MarkFresh();
    return false;
  }

  std::string str;
  {
    Buffer buf(*this);
    Converter::ConvertMemberExpr(expr);
    str = std::move(buf).str();
  }

  if (auto *field = clang::dyn_cast<clang::FieldDecl>(member);
      field && field->isMutable()) {
    auto *base = expr->getBase();
    auto object_type = expr->isArrow() ? base->getType()->getPointeeType()
                                       : base->getType().getNonReferenceType();
    if (!isRValue() && object_type.isConstQualified()) {
      if (isAddrOf()) {
        EmitFresh(std::format("(&raw const {}).cast_mut()", str));
        return false;
      }
      str = std::format("(*(&raw const {}).cast_mut())", str);
    }
  }

  if (isAddrOf()) {
    bool is_reference_type = member->getType()->isReferenceType();
    if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(member)) {
      is_reference_type |= method->getReturnType()->isReferenceType();
    }

    if (is_reference_type || RuleRegistry::ReturnsPointer(ctx_, expr)) {
      MarkNotFresh();
    } else {
      StrCat(token::kRef,
             expr->getType().isConstQualified() ? "" : keyword_mut_);
      MarkFresh();
    }
    StrCat(str);
    return false;
  }

  if (member->getType()->isReferenceType()) {
    EmitDeref(std::move(str), member->getType().getNonReferenceType());
    return false;
  }

  if (member->getType()->isFunctionPointerType()) {
    PushParen paren(*this);
    StrCat(str);
    SetValueFreshness(expr->getType());
    return false;
  }

  StrCat(str);
  if (clang::isa<clang::CXXMethodDecl>(member)) {
    MarkFresh();
  } else {
    SetValueFreshness(expr->getType());
  }
  return false;
}

void Converter::SetUFCSReceiver(clang::Expr *base, bool is_arrow,
                                const clang::CXXMethodDecl *method) {
  bool is_mut = MethodNeedsMutableReceiver(method);
  bool takes_pointer = GetRecordTrait(method) || IsMethodOnPtr(method);
  if (clang::isa<clang::CXXThisExpr>(base->IgnoreParenImpCasts()) &&
      !AsLambdaOperatorCall(curr_function_)) {
    if (takes_pointer) {
      ufcs_receiver_ = ConvertFreshRValue(base);
      return;
    }
    if (!ThisIsRustPtr()) {
      ufcs_receiver_ = keyword::kSelfValue;
      return;
    }
  }
  Buffer buf(*this);
  PushExprKind push(*this, ExprKind::LValue);
  if (takes_pointer && (is_arrow || !IsTemporaryObject(ctx_, base))) {
    StrCat(is_mut ? "&raw mut" : "&raw const");
  } else {
    StrCat(is_mut ? "&mut" : "&");
  }
  if (is_arrow) {
    ConvertArrow(base);
  } else {
    Convert(base);
  }
  ufcs_receiver_ = std::move(buf).str();
}

void Converter::ConvertMemberExpr(clang::MemberExpr *expr) {
  if (auto mapped = GetMappedAsString(expr); !mapped.empty()) {
    if (auto type = expr->getMemberDecl()->getType();
        IsReferenceToObject(type)) {
      mapped =
          std::format("({}.as_ptr() as {})", mapped,
                      ToString(ctx_.getPointerType(type->getPointeeType())));
    }
    if (RuleRegistry::ReturnsPointer(ctx_, expr) && !isAddrOf() &&
        !Mapper::IsRefExpr(ctx_, expr)) {
      PushParen paren(*this);
      StrCat(token::kStar, mapped);
    } else {
      StrCat(mapped);
    }
    return;
  }

  // A field of the result of a call is read in the block of the temporaries
  // of the arguments of the call.
  if (auto *call = GetFieldReadCall(expr);
      call && (!field_read_call_ || field_read_call_->call != call)) {
    FieldReadCall read{call, ""};
    std::string str;
    {
      ScopedValue push_read(field_read_call_, &read);
      Buffer buf(*this);
      ConvertMemberExpr(expr);
      str = std::move(buf).str();
    }
    if (read.temporary_bindings.empty()) {
      StrCat(str);
    } else {
      StrCat(std::format("{{ {} {} }}", read.temporary_bindings, str));
    }
    return;
  }

  auto *member = expr->getMemberDecl();
  auto *base = expr->getBase();
  bool base_is_this = clang::isa<clang::CXXThisExpr>(base->IgnoreCasts()) &&
                      !ThisIsRustPtr() && !AsLambdaOperatorCall(curr_function_);
  bool bound_object = isAddrOf() && clang::isa<clang::MaterializeTemporaryExpr>(
                                        base->IgnoreImpCasts());
  PushExprKind push(*this, isLValue() ? ExprKind::LValue : ExprKind::RValue);
  if (base_is_this) {
    StrCat(keyword::kSelfValue);
  } else if (expr->isArrow()) {
    ConvertArrow(base);
  } else if (bound_object) {
    StrCat(DerefPtrExpr(ConvertFreshPointer(base), base->getType()));
  } else {
    Convert(base);
  }

  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(member);
      method && IsOverloadedMethod(method)) {
    StrCat(token::kDot);
    StrCat(GetMethodName(method));
  } else if (member->getDeclName().isIdentifier()) {
    StrCat(token::kDot);
    StrCat(GetNamedDeclAsString(member));
  }
}

bool Converter::DeferTemporaries(const clang::Expr *call,
                                 const TempMaterializationCtx *temps) {
  if (!temps || !field_read_call_ || field_read_call_->call != call) {
    return false;
  }
  field_read_call_->temporary_bindings = temps->temporary_bindings;
  return true;
}

// The call whose result expr reads a field of, through fields of fields.
const clang::Expr *Converter::GetFieldReadCall(const clang::MemberExpr *expr) {
  const clang::Expr *base = expr;
  while (auto *member = clang::dyn_cast<clang::MemberExpr>(base)) {
    if (member->isArrow()) {
      return nullptr;
    }
    base = member->getBase()->IgnoreParenImpCasts();
  }
  return clang::isa<clang::CallExpr>(base) ? base : nullptr;
}

bool Converter::ThisIsRustPtr() const {
  auto *method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(curr_function_);
  return method && (GetRecordTrait(method) || IsMethodOnPtr(method) ||
                    clang::isa<clang::CXXConstructorDecl>(method));
}

bool Converter::VisitCXXThisExpr(clang::CXXThisExpr *expr) {
  if (auto field = AsLambdaCaptureThis(curr_function_)) {
    auto name = GetNamedDeclAsString(field);
    EmitFresh(field->getType()->isPointerType()
                  ? name
                  : std::format("(&raw mut {})", name));
    return false;
  }
  if (ThisIsRustPtr()) {
    StrCat("this");
  } else {
    PushParen paren(*this);
    StrCat(keyword::kSelfValue, keyword::kAs, ToString(expr->getType()));
  }
  MarkFresh();
  return false;
}

bool Converter::VisitOpaqueValueExpr(clang::OpaqueValueExpr *expr) {
  // The common expression of an array init loop uses the indices of the
  // loops outside it.
  auto outer = array_init_outer_depth_.find(expr);
  if (outer == array_init_outer_depth_.end()) {
    Convert(expr->getSourceExpr());
    return false;
  }
  ScopedValue indices(array_init_indices_,
                      std::vector(array_init_indices_.begin(),
                                  array_init_indices_.begin() + outer->second));
  Convert(expr->getSourceExpr());
  return false;
}

bool Converter::VisitArrayInitIndexExpr(clang::ArrayInitIndexExpr *expr) {
  EmitFresh(array_init_indices_.back());
  return false;
}

bool Converter::VisitArrayInitLoopExpr(clang::ArrayInitLoopExpr *expr) {
  if (BuildsInStorage(expr)) {
    if (!ConvertInBlockStorage(expr)) {
      auto receiver = in_place_.receiver;
      array_init_outer_depth_[expr->getCommonExpr()] =
          array_init_indices_.size();
      ConvertElementsIntoStorage(receiver, 0, GetArraySize(expr->getType()),
                                 [&](std::string_view element) {
                                   ConvertIntoStorage(expr->getSubExpr(),
                                                      std::string(element));
                                 });
    }
    return false;
  }
  StrCat(std::format("std::array::from_fn::<_, {}, _>",
                     GetArraySize(expr->getType())));
  PushParen paren(*this);
  auto depth = array_init_indices_.size();
  array_init_outer_depth_[expr->getCommonExpr()] = depth;
  ScopedPush index(array_init_indices_,
                   depth == 0 ? "__i" : std::format("__i{}", depth + 1));
  StrCat(std::format("|{}: usize|", array_init_indices_.back()));
  ConvertVarInit(expr->getSubExpr()->getType(), expr->getSubExpr());
  MarkFresh();
  return false;
}

bool Converter::VisitInitListExpr(clang::InitListExpr *expr) {
  auto *syntactic = expr->isSyntacticForm() ? expr : expr->getSyntacticForm();
  if (auto form = expr->getSemanticForm())
    expr = form;
  if (in_place_.expr == syntactic) {
    in_place_.expr = expr;
  }

  if (expr->isTransparent()) {
    ForwardsStorage(expr, expr->getInit(0));
    Convert(expr->getInit(0));
    return false;
  }

  if (BuildsInStorage(expr)) {
    if (!ConvertInBlockStorage(expr)) {
      auto receiver = in_place_.receiver;
      ConvertInitListIntoStorage(expr, receiver);
    }
    return false;
  }

  auto qual_type = expr->getType();
  if (qual_type->isScalarType()) {
    ConvertScalarInitList(expr);
  } else if (qual_type->isRecordType()) {
    ConvertRecordInitList(expr, syntactic->getNumInits() == 0);
  } else if (IsInitExprOfStringLiteral(expr)) {
    Convert(expr->getInit(0)->IgnoreParenImpCasts());
  } else {
    ConvertArrayInitList(expr);
  }
  MarkFresh();
  return false;
}

bool Converter::VisitCXXParenListInitExpr(clang::CXXParenListInitExpr *expr) {
  auto *list = new (ctx_) clang::InitListExpr(
      ctx_, expr->getBeginLoc(), expr->getInitExprs(), expr->getEndLoc(),
      /*isExplicit=*/false);
  list->setType(expr->getType());
  if (auto *field = expr->getInitializedFieldInUnion()) {
    list->setInitializedFieldInUnion(field);
  } else if (auto *filler = expr->getArrayFiller()) {
    list->setArrayFiller(filler);
  }
  if (in_place_.expr == expr) {
    in_place_.expr = list;
  }
  Convert(list);
  return false;
}

void Converter::ConvertScalarInitList(clang::InitListExpr *expr) {
  assert(expr->getNumInits() < 2 && "Excess elements in scalar initializer");
  if (expr->getNumInits() > 0) {
    auto init = expr->getInit(0);
    ConvertVarInit(init->getType(), init);
  } else {
    StrCat(GetDefaultAsString(expr->getType()));
  }
}

void Converter::ConvertRecordInitList(clang::InitListExpr *expr,
                                      bool is_empty) {
  auto qual_type = expr->getType();
  auto *cxx = qual_type->getAsCXXRecordDecl();
  if (is_empty && (!cxx || cxx->isUnion() || !IsUserDefinedDecl(cxx) ||
                   cxx->hasTrivialDefaultConstructor())) {
    StrCat(GetDefaultAsString(qual_type));
    return;
  }
  if (auto str = GetMappedAsString(expr, expr->getInits(), expr->getNumInits());
      !str.empty()) {
    StrCat(str);
    return;
  }

  const auto *record = qual_type->getAsRecordDecl();
  assert(IsUserDefinedDecl(record) && "aggregate list without a rule");
  if (record->isUnion()) {
    auto *field = expr->getInitializedFieldInUnion();
    assert(field && expr->getNumInits() == 1);
    ConvertUnionInitList(expr, field);
    return;
  }
  StrCat(GetUnsafeTypeAsString(qual_type));
  PushBrace brace(*this);
  unsigned i = 0;
  for (const auto *field : record->fields()) {
    StrCat(GetNamedDeclAsString(field), token::kColon);
    ConvertFieldInit(field,
                     i < expr->getNumInits() ? expr->getInit(i++) : nullptr);
    StrCat(token::kComma);
  }
}

void Converter::ConvertUnionInitList(clang::InitListExpr *expr,
                                     const clang::FieldDecl *field) {
  StrCat(GetUnsafeTypeAsString(expr->getType()));
  PushBrace brace(*this);
  StrCat(GetNamedDeclAsString(field), token::kColon);
  ConvertFieldInit(field, expr->getInit(0));
}

namespace {
// Whether expr is a side-effect-free constant equal to the value-initialized
// (zero) value of its type, i.e., the value of an ImplicitValueInitExpr.
bool IsZeroValue(const clang::Expr *expr, const clang::ASTContext &ctx) {
  clang::Expr::EvalResult result;
  if (expr->isValueDependent() || !expr->EvaluateAsRValue(result, ctx) ||
      result.HasSideEffects) {
    return false;
  }
  const auto &val = result.Val;
  if (val.isInt()) {
    return val.getInt().isZero();
  }
  if (val.isFloat()) {
    return val.getFloat().isPosZero();
  }
  return false;
}
} // namespace

bool Converter::IsBroadcastArrayInitList(clang::InitListExpr *expr) {
  auto *arr_ty = ctx_.getAsConstantArrayType(expr->getType());
  if (!arr_ty || arr_ty->getSize().ule(1) || !expr->hasArrayFiller() ||
      !TypeIsCopyable(arr_ty->getElementType())) {
    return false;
  }
  auto *filler = expr->getArrayFiller();
  if (filler->HasSideEffects(ctx_)) {
    return false;
  }
  // Explicit initializers must have the same value as the filler. This can
  // only be checked for a value-initialized filler, e.g., int a[10] = {0};
  if (expr->getNumInits() == 0) {
    return true;
  }
  return clang::isa<clang::ImplicitValueInitExpr>(filler) &&
         llvm::all_of(expr->inits(), [&](const clang::Expr *init) {
           return IsZeroValue(init, ctx_);
         });
}

void Converter::ConvertArrayInitList(clang::InitListExpr *expr) {
  PushBracket bracket(*this);
  auto element_type = ctx_.getAsArrayType(expr->getType())->getElementType();
  if (IsBroadcastArrayInitList(expr)) {
    // All elements have the same Copy value: emit [filler; N].
    ConvertVarInit(element_type, expr->getArrayFiller());
    auto size = ctx_.getAsConstantArrayType(expr->getType())->getSize();
    StrCat(std::format("; {}", GetNumAsString(size).c_str()));
    return;
  }
  for (auto *init : expr->inits()) {
    ConvertVarInit(element_type, init);
    StrCat(token::kComma);
  }
  if (expr->hasArrayFiller()) {
    if (auto arr_ty = ctx_.getAsConstantArrayType(expr->getType())) {
      assert((arr_ty->getSize().getZExtValue() - expr->getNumInits()) &&
             "Number of initializers should be less than total size of array");
      for (unsigned i = 0;
           i < arr_ty->getSize().getZExtValue() - expr->getNumInits(); ++i) {
        ConvertVarInit(expr->getArrayFiller()->getType(),
                       expr->getArrayFiller());
        StrCat(token::kComma);
      }
    }
  }
}

bool Converter::VisitCompoundLiteralExpr(clang::CompoundLiteralExpr *expr) {
  auto record = expr->getType()->getAsRecordDecl();
  if (!record || !record->hasAttr<clang::TransparentUnionAttr>()) {
    Convert(expr->getInitializer());
    return false;
  }
  auto init = clang::cast<clang::InitListExpr>(expr->getInitializer());
  assert(init->getNumInits() == 1);
  PushExprKind push(*this, ExprKind::RValue);
  Convert(init->getInit(0));
  return false;
}

bool Converter::VisitArraySubscriptExpr(clang::ArraySubscriptExpr *expr) {
  auto *base = expr->getBase();
  if (base->IgnoreCasts()->getType()->isPointerType() ||
      clang::isa<clang::StringLiteral>(base->IgnoreCasts())) {
    ConvertPointerSubscript(expr);
  } else {
    ConvertArraySubscript(base, expr->getIdx(), expr->getType());
  }
  return false;
}

bool Converter::VisitCXXNullPtrLiteralExpr(clang::CXXNullPtrLiteralExpr *expr) {
  EmitNullPointer();
  return false;
}

void Converter::EmitNullPointer() { EmitFresh("std::ptr::null_mut()"); }

bool Converter::VisitVAArgExpr(clang::VAArgExpr *expr) {
  auto va_list_expr = expr->getSubExpr();
  if (expr->getType()->isFunctionPointerType()) {
    StrCat("std::mem::transmute::<*mut ::libc::c_void", token::kComma);
    Convert(expr->getType());
    StrCat('>');
    PushParen paren(*this);
    {
      PushExprKind push(*this, ExprKind::RValue);
      Convert(va_list_expr);
    }
    EmitFresh(".arg::<*mut ::libc::c_void>()");
    return false;
  }
  Convert(va_list_expr);
  StrCat(".arg::<");
  Convert(expr->getType());
  EmitFresh(">()");
  return false;
}

bool Converter::VisitGNUNullExpr(clang::GNUNullExpr *expr) {
  EmitNullPointer();
  return false;
}

bool Converter::VisitCXXNewExpr(clang::CXXNewExpr *expr) {
  auto pointee = std::exchange(new_pointee_, std::nullopt);
  if (expr->isArray()) {
    if (auto *init = llvm::dyn_cast_or_null<clang::InitListExpr>(
            expr->getInitializer())) {
      StrCat("Box::leak(Box::new(");
      Convert(init);
      StrCat("))");
    } else if (auto *construct = GetArrayNewElementConstruct(ctx_, expr)) {
      PushBrace block(*this);
      auto record_name =
          GetRecordName(construct->getConstructor()->getParent());
      StrCat(std::format(
          "let __n = ({0}) as usize; let __p: &mut [{1}] = "
          "Box::leak((0..__n).map(|_| <{1}>::zero_init()).collect::<Box<[{1}]>>"
          "());",
          ToString(*expr->getArraySize()), record_name));
      StrCat("for __i in 0..__n");
      {
        PushBrace loop(*this);
        ConstructInPlace(construct, "&raw mut __p[__i]");
      }
      StrCat("__p");
    } else {
      assert(expr->getArraySize().has_value());
      auto array_size_as_string = ToString(*expr->getArraySize());
      auto alloc_type_as_string = ToString(expr->getAllocatedType());
      auto default_alloc_type_as_string =
          GetDefaultAsString(expr->getAllocatedType());
      auto new_array_as_string =
          std::format("Box::leak((0..{}).map(|_| {}).collect::<Box<[{}]>>())",
                      array_size_as_string, default_alloc_type_as_string,
                      alloc_type_as_string);
      StrCat(new_array_as_string);
    }
    if (!curr_init_type_.empty() && curr_init_type_.back()->isPointerType()) {
      StrCat(".as_mut_ptr()");
    }
  } else if (expr->getInitializer() &&
             BuildsInStorage(expr->getInitializer())) {
    PushBrace block(*this);
    StrCat(std::format(
        "let __p: *mut {0} = Box::leak(Box::new(<{0}>::"
        "zero_init()));",
        GetUnboxedTypeAsString(expr->getAllocatedType().getUnqualifiedType())));
    ConstructInPlace(expr->getInitializer(), "__p");
    StrCat("__p");
  } else if (pointee) {
    StrCat(
        std::format("(Box::leak(Box::new({})) as {})",
                    expr->getInitializer()
                        ? ConvertScalarCast(ToString(expr->getInitializer()),
                                            expr->getAllocatedType(), *pointee)
                        : GetDefaultAsString(*pointee),
                    ToString(ctx_.getPointerType(*pointee))));
  } else {
    auto initializer_as_string =
        expr->getInitializer() ? ToString(expr->getInitializer())
                               : GetDefaultAsString(expr->getAllocatedType());
    auto new_as_string =
        std::format("(Box::leak(Box::new({})) as {})", initializer_as_string,
                    ToString(expr->getType()));
    StrCat(new_as_string);
  }
  MarkFresh();
  return false;
}

bool Converter::VisitCXXDeleteExpr(clang::CXXDeleteExpr *expr) {
  auto *argument = expr->getArgument();
  auto destroyed_type = expr->getDestroyedType();
  PushBrace brace(*this);
  StrCat(keyword::kLet, "__p", token::kAssign, ToString(argument),
         token::kSemiColon);
  StrCat("if !__p.is_null()");
  PushBrace not_null(*this);
  if (!TypeNeedsDestruction(destroyed_type)) {
    EmitDeallocation(expr, "__p");
    return false;
  }
  auto record_name = ToString(destroyed_type);
  if (expr->isArrayForm()) {
    StrCat(
        std::format("for __i in (0..libcc2rs::malloc_usable_size(__p as *mut "
                    "::libc::c_void) / ::std::mem::size_of::<{0}>()).rev() {{ "
                    "Destructible::destroy(__p.add(__i)); }}",
                    record_name));
  } else {
    StrCat("Destructible::destroy(__p)", token::kSemiColon);
  }
  EmitDeallocation(expr, "__p");
  return false;
}

void Converter::EmitDeallocation(clang::CXXDeleteExpr *expr,
                                 const std::string &argument_as_string) {
  if (expr->isArrayForm()) {
    auto destroyed_type = expr->getDestroyedType();
    auto type = ToString(destroyed_type);
    bool is_const = destroyed_type.isConstQualified();
    StrCat(std::format(
        R"(::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts{0}({1},
            libcc2rs::malloc_usable_size({1} as *mut ::libc::c_void) /
            ::std::mem::size_of::<{2}>()){3})))",
        is_const ? "" : "_mut", argument_as_string, type,
        is_const ? std::format(" as *const [{0}] as *mut [{0}]", type) : ""));
  } else {
    bool cast_mut = !IsMut(expr->getDestroyedType());
    StrCat(std::format("::std::mem::drop(Box::from_raw({}{}))",
                       argument_as_string, cast_mut ? ".cast_mut()" : ""));
  }
}

void Converter::ConvertArrayConstruct(clang::CXXConstructExpr *expr) {
  if (!BuildsInStorage(expr)) {
    ConvertArrayCXXConstructExpr(expr);
    return;
  }
  if (!ConvertInBlockStorage(expr)) {
    auto receiver = in_place_.receiver;
    ConvertArrayConstructIntoStorage(expr, expr->getType(), receiver);
  }
}

void Converter::ConvertArrayCXXConstructExpr(clang::CXXConstructExpr *expr) {
  StrCat(std::format("std::array::from_fn::<_, {}, _>",
                     GetArraySize(expr->getType())));
  PushParen paren(*this);
  StrCat("|_|");
  Convert(GetElementConstruct(expr));
}

clang::CXXConstructExpr *
Converter::GetElementConstruct(clang::CXXConstructExpr *expr) {
  return MakeConstructExpr(ctx_, ctx_.getBaseElementType(expr->getType()),
                           expr->getConstructor(),
                           llvm::ArrayRef(expr->getArgs(), expr->getNumArgs()));
}

void Converter::ConvertCXXConstructExprArgs(clang::CXXConstructExpr *expr) {
  if (ConvertInBlockStorage(expr)) {
    return;
  }
  HoistMaterializedTempBindings hoist_temps(*this, /*as_block=*/true);
  auto ctor = expr->getConstructor();
  ScopedValue inline_args(inline_temporaries_,
                          !IsUserDefinedDecl(ctor->getParent()));
  bool is_derived = IsDerivedCopyOrMove(ctor);
  bool is_init = is_derived || GetInitMethod(ctor).has_value();
  std::string args;
  for (unsigned i = 0; i < ctor->getNumParams(); ++i) {
    assert(i < expr->getNumArgs());
    clang::Expr *arg = expr->getArg(i);
    if (auto *default_arg = clang::dyn_cast<clang::CXXDefaultArgExpr>(arg)) {
      arg = default_arg->getExpr();
    }
    auto converted = ConvertArg(expr, [&] {
      auto type = ctor->getParamDecl(i)->getType();
      if (UsesReturnSlot(type)) {
        StrCat(std::format("{}::bind({})", GetParameterObjectMarker(),
                           CreateTemporary(arg, type).Expression()));
      } else {
        ConvertVarInit(type, arg);
      }
    });
    if (auto type = ctor->getParamDecl(i)->getType();
        is_init && IsReferenceToObject(type)) {
      converted = std::format("{}::bind({})",
                              GetReferenceMarker(type->isRValueReferenceType()),
                              converted);
    } else if (is_init && UsesPointerMarker(type)) {
      converted = std::format("{}::bind({})", GetPointerMarker(), converted);
    }
    args += std::format("{}{}", i ? ", " : "", converted);
  }
  if (in_place_.object_tail && hoist_temps.empty() &&
      full_expression_temporaries_->empty() && !is_derived) {
    auto record_name = GetRecordName(ctor->getParent());
    if (auto name = GetCtorName(ctor); name == kConstructName) {
      in_place_.object_tail->emplace(std::format("{}({})", record_name, args));
    } else {
      in_place_.object_tail->emplace(
          std::format("{}::{}({})", record_name, name, args));
    }
    return;
  }
  auto path =
      is_derived
          ? std::format("<{} as {}>::{}", GetRecordName(ctor->getParent()),
                        GetRecordTrait(ctor)->name,
                        GetRecordTrait(ctor)->method)
          : std::format("{}::{}", GetRecordName(ctor->getParent()),
                        GetCtorName(ctor));
  StrCat(std::format("{}({}{}{})", path, in_place_.receiver,
                     args.empty() ? "" : ", ", args));
}

void Converter::ConstructInPlace(clang::Expr *init, std::string receiver) {
  ConvertFullExpression([&] { ConvertIntoStorage(init, std::move(receiver)); });
  StrCat(token::kSemiColon);
}

void Converter::ConvertIntoStorage(clang::Expr *expr, std::string receiver,
                                   std::optional<std::string> *object_tail) {
  PushExprKind push(*this, ExprKind::Void);
  ScopedValue in_place(in_place_, {expr, std::move(receiver), object_tail});
  Convert(expr);
}

bool Converter::ForwardsStorage(const clang::Expr *expr,
                                const clang::Expr *operand) {
  if (in_place_.expr != expr) {
    return false;
  }
  in_place_.expr = operand;
  return true;
}

void Converter::ConvertConditionalIntoStorage(
    clang::ConditionalOperator *expr) {
  auto receiver = in_place_.receiver;
  auto branch = [&](clang::Expr *branch_expr) {
    PushBrace brace(*this);
    BuildOrWriteIntoStorage(branch_expr->getType(), branch_expr, receiver);
    StrCat(token::kSemiColon);
  };
  StrCat(keyword::kIf);
  ConvertIfCondition(expr->getCond());
  branch(expr->getTrueExpr());
  StrCat(keyword::kElse);
  branch(expr->getFalseExpr());
}

void Converter::BuildOrWriteIntoStorage(clang::QualType type, clang::Expr *expr,
                                        std::string_view receiver) {
  if (BuildsInStorage(expr)) {
    ConvertIntoStorage(expr, std::string(receiver));
    return;
  }
  std::string value;
  {
    Buffer buf(*this);
    ConvertStoredValue(type, expr);
    value = std::move(buf).str();
  }
  StrCat(std::format("({}).write({})", receiver, value));
}

void Converter::ConvertStoredValue(clang::QualType type, clang::Expr *expr) {
  PushExprKind push(*this, ExprKind::RValue);
  ConvertVarInit(type, expr);
}

void Converter::ConvertInitListIntoStorage(const clang::InitListExpr *list,
                                           std::string_view receiver) {
  PushBrace block(*this);
  auto element = [&](clang::QualType type, const clang::Expr *init,
                     std::string_view element_receiver) {
    BuildOrWriteIntoStorage(type, const_cast<clang::Expr *>(init),
                            element_receiver);
    StrCat(token::kSemiColon);
  };
  if (auto *array_type = ctx_.getAsConstantArrayType(list->getType())) {
    auto element_type = array_type->getElementType();
    unsigned index = 0;
    for (auto *init : list->inits()) {
      element(element_type, init,
              GetElementReceiver(receiver, std::to_string(index++)));
    }
    if (list->hasArrayFiller()) {
      ConvertElementsIntoStorage(
          receiver, index, array_type->getSize().getZExtValue(),
          [&](std::string_view element_receiver) {
            element(element_type, list->getArrayFiller(), element_receiver);
          });
    }
    return;
  }
  auto *record = list->getType()->getAsRecordDecl();
  if (auto *cxx_record = clang::dyn_cast<clang::CXXRecordDecl>(record)) {
    ENSURE(cxx_record->getNumBases() == 0);
  }
  unsigned index = 0;
  for (const auto *field : record->fields()) {
    assert(index < list->getNumInits());
    element(field->getType(), list->getInit(index++),
            GetFieldReceiver(receiver, GetNamedDeclAsString(field)));
  }
}

void Converter::ConvertArrayConstructIntoStorage(clang::CXXConstructExpr *expr,
                                                 clang::QualType type,
                                                 std::string_view receiver) {
  auto element_type = ctx_.getAsConstantArrayType(type)->getElementType();
  ConvertElementsIntoStorage(
      receiver, 0, GetArraySize(type), [&](std::string_view element) {
        if (element_type->isArrayType()) {
          ConvertArrayConstructIntoStorage(expr, element_type, element);
        } else {
          ConvertIntoStorage(GetElementConstruct(expr), std::string(element));
        }
      });
}

void Converter::ConvertElementsIntoStorage(
    std::string_view receiver, uint64_t begin, uint64_t end,
    const std::function<void(std::string_view)> &element) {
  if (begin == end) {
    return;
  }
  ScopedPush index(array_init_indices_, NewTempName());
  StrCat(
      std::format("for {} in {}..{}", array_init_indices_.back(), begin, end));
  PushBrace body(*this);
  element(GetElementReceiver(receiver, array_init_indices_.back()));
  StrCat(token::kSemiColon);
}

bool Converter::ConvertInBlockStorage(clang::Expr *producer) {
  assert(BuildsInStorage(producer));
  if (in_place_.expr == producer) {
    return false;
  }
  PushBrace block(*this);
  StrCat(CreatePlacementStorage(producer->getType()));
  ConvertIntoStorage(producer, GetPlacementReceiver());
  StrCat(token::kSemiColon);
  if (!isVoid()) {
    StrCat(TakePlacementValue(producer->getType()));
  }
  MarkFresh();
  return true;
}

bool Converter::ConstructsVarInPlace(clang::VarDecl *decl) {
  return decl->isLocalVarDecl() && !decl->isStaticLocal() &&
         !IsGlobalVar(decl) && decl->hasInit() &&
         CanConstructVarInPlace(decl) && BuildsInStorage(decl->getInit());
}

void Converter::EmitLocalObject(clang::VarDecl *decl) {
  auto name = GetNamedDeclAsString(decl);
  if (decl->getType()->isArrayType()) {
    StrCat(CreatePlacementStorage(decl->getType(), name));
    ConstructInPlace(decl->getInit(), GetPlacementReceiver(name));
    EmitScopedDestructor(decl);
    return;
  }
  std::optional<std::string> tail;
  std::string declarations;
  std::string init;
  {
    Buffer buf(*this);
    ScopedValue scope(full_expression_temporaries_, &declarations);
    ConvertIntoStorage(decl->getInit(), GetStorageReceiver(name), &tail);
    init = std::move(buf).str();
  }
  if (!tail) {
    tail = std::format(
        "({}), |{}| {}",
        GetUnboxedTypeAsString(decl->getInit()->getType().getUnqualifiedType()),
        name,
        declarations.empty() ? init
                             : std::format("{{ {}{} }}", declarations, init));
  }
  StrCat(std::format("object!({}, {});", name, *tail));
}

std::string Converter::GetStorageReceiver(std::string_view name) const {
  return std::string(name);
}

std::string Converter::ConvertObjectOperand(clang::Expr *expr, bool is_arrow) {
  Buffer buf(*this);
  PushExprKind push(*this, ExprKind::LValue);
  if (is_arrow) {
    ConvertArrow(expr);
  } else {
    Convert(expr);
  }
  return std::move(buf).str();
}

const char *Converter::GetConstructorSelf() const { return "this: *mut Self"; }

std::string Converter::CreatePlacementStorage(clang::QualType type,
                                              std::string_view name) {
  return std::format("let mut {}: {} = {};", name, PlacementStorageType(type),
                     PlacementStorageValue(type));
}

std::string Converter::PlacementStorageType(clang::QualType type) {
  return GetUnboxedTypeAsString(type.getUnqualifiedType());
}

std::string Converter::PlacementStorageValue(clang::QualType) {
  return "ZeroInitialization::zero_init()";
}

std::string Converter::GetPlacementReceiver(std::string_view name) const {
  return std::format("&raw mut {}", name);
}

std::string Converter::GetFieldPlacementReceiver(std::string_view field) const {
  return GetFieldReceiver("this", field);
}

std::string Converter::GetFieldReceiver(std::string_view receiver,
                                        std::string_view field) const {
  return std::format("&raw mut (*{}).{}", receiver, field);
}

std::string Converter::GetElementReceiver(std::string_view receiver,
                                          std::string_view index) const {
  return std::format("&raw mut (*{})[{}]", receiver, index);
}

const char *Converter::GetDelegatingReceiver() const { return "this"; }

bool Converter::CanConstructVarInPlace(const clang::VarDecl *decl) const {
  return true;
}

std::string Converter::TakePlacementValue(clang::QualType) { return "__v"; }

std::string Converter::GetReturnSlotReceiver(std::string_view slot) const {
  return std::string(slot);
}

std::string Converter::GetReturnSlotArg(std::string_view receiver) const {
  return std::string(receiver);
}

std::string Converter::GetReturnSlotParam(clang::QualType type) {
  return std::format("__return: {},",
                     ToString(ctx_.getPointerType(type.getUnqualifiedType())));
}

bool Converter::VisitCXXConstructExpr(clang::CXXConstructExpr *expr) {
  if (expr->isElidable()) {
    auto *source = expr->getArg(0)->IgnoreImplicit();
    Convert(ForwardsStorage(expr, source) ? source : expr->getArg(0));
    return false;
  }

  if (RuleRegistry::ReturnsInSlot(ctx_, expr) && ConvertInBlockStorage(expr)) {
    return false;
  }

  auto *ctor = expr->getConstructor();
  bool trivial_move = ctor->isMoveConstructor() && ctor->isTrivial() &&
                      !RuleRegistry::ReturnsInSlot(ctx_, expr);
  if (auto str = trivial_move ? std::string()
                              : GetMappedAsString(expr, expr->getArgs(),
                                                  expr->getNumArgs());
      !str.empty()) {
    StrCat(str);
    if (!IsPassThroughRule(expr)) {
      MarkFresh();
    }
    return false;
  }

  if (IsLambdaCopyOrMoveConstructor(ctor)) {
    Convert(expr->getArg(0));
    EmitFresh(std::format(".{}()", GetCopyOrMoveName(ctor)));
    return false;
  }

  // A library type copies the objects it holds with their copy constructors.
  if (IsPassThroughConstructor(ctor) && ctor->isCopyConstructor() &&
      HasUserCopyConstructor(ctor->getParent())) {
    EmitFresh(ConvertCopyThroughPointer(ConvertPointer(expr->getArg(0))));
    return false;
  }

  if (IsPassThroughConstructor(ctor)) {
    Convert(expr->getArg(0));
    if ((ctor->isCopyConstructor() || IsDefaultedMoveConstructor(ctor) ||
         trivial_move) &&
        !TypeIsCopyable(expr->getType())) {
      EmitFresh(".clone()");
    }
    return false;
  }

  if ((ctor->isDefaultConstructor() &&
       !(ctor->isUserProvided() && IsUserDefinedDecl(ctor)) &&
       !IsConvertibleDefaultConstructor(ctor)) ||
      (ConstructsDefaultValue(ctor) && in_place_.expr != expr)) {
    EmitFresh(GetDefaultAsString(expr->getType()));
    return false;
  }

  if (expr->getType()->isArrayType()) {
    ConvertArrayConstruct(expr);
  } else {
    ConvertCXXConstructExprArgs(expr);
  }
  MarkFresh();
  return false;
}

bool Converter::VisitUnaryExprOrTypeTraitExpr(
    clang::UnaryExprOrTypeTraitExpr *expr) {
  const char *fn = nullptr;
  switch (expr->getKind()) {
  case clang::UnaryExprOrTypeTrait::UETT_SizeOf:
    fn = "size_of";
    break;
  case clang::UnaryExprOrTypeTrait::UETT_AlignOf:
  case clang::UnaryExprOrTypeTrait::UETT_PreferredAlignOf:
    fn = "align_of";
    break;
  default:
    // FIXME: improve error handling
    log() << "unsupported unary expr or type trait expr\n";
    return false;
  }
  EmitFresh(std::format("::std::mem::{}::<{}>()", fn,
                        GetUnsafeTypeAsString(expr->getTypeOfArgument())));
  return false;
}

bool Converter::VisitConceptSpecializationExpr(
    clang::ConceptSpecializationExpr *expr) {
  assert(!expr->isValueDependent());
  EmitBoolLiteral(expr->isSatisfied());
  return false;
}

bool Converter::VisitRequiresExpr(clang::RequiresExpr *expr) {
  assert(!expr->isValueDependent());
  EmitBoolLiteral(expr->isSatisfied());
  return false;
}

void Converter::EmitEvaluatedInt(clang::Expr *expr) {
  clang::Expr::EvalResult result;
  ENSURE(expr->EvaluateAsInt(result, ctx_));
  EmitFresh(std::to_string(result.Val.getInt().getExtValue()));
}

bool Converter::VisitTypeTraitExpr(clang::TypeTraitExpr *expr) {
  EmitEvaluatedInt(expr);
  return false;
}

bool Converter::VisitSizeOfPackExpr(clang::SizeOfPackExpr *expr) {
  EmitEvaluatedInt(expr);
  return false;
}

bool Converter::VisitOffsetOfExpr(clang::OffsetOfExpr *expr) {
  std::string member_path;
  for (unsigned i = 0; i < expr->getNumComponents(); ++i) {
    const clang::OffsetOfNode &node = expr->getComponent(i);
    ENSURE(node.getKind() == clang::OffsetOfNode::Field);
    if (!member_path.empty()) {
      member_path += '.';
    }
    member_path += GetNamedDeclAsString(node.getField());
  }
  EmitFresh(
      std::format("::std::mem::offset_of!({}, {})",
                  GetUnsafeTypeAsString(expr->getTypeSourceInfo()->getType()),
                  member_path));
  return false;
}

bool Converter::VisitEnumDecl(clang::EnumDecl *decl) {
  ENSURE(decl_ids_.insert(GetID(decl)).second);
  if (Mapper::Contains(ctx_, ctx_.getCanonicalTagType(decl))) {
    return false;
  }
  auto name = GetRecordName(decl);
  StrCat(std::format("pub type {} = {};", name,
                     GetUnsafeTypeAsString(decl->getIntegerType())));
  bool is_bool = decl->getIntegerType()->isBooleanType();
  for (auto e : decl->enumerators()) {
    llvm::SmallVector<char, 32> init;
    e->getInitVal().toString(init, 10);
    std::string value(init.data(), init.size());
    if (is_bool) {
      value = e->getInitVal().getBoolValue() ? "true" : "false";
    }
    StrCat(
        std::format("pub const {}: {} = {};", EnumeratorName(e), name, value));
  }
  return false;
}

std::string
Converter::EnumeratorName(const clang::EnumConstantDecl *decl) const {
  auto *enum_decl = clang::cast<clang::EnumDecl>(decl->getDeclContext());
  return std::format("{}_{}", GetRecordName(enum_decl),
                     std::string_view(decl->getName()));
}

bool Converter::VisitCXXDefaultArgExpr(clang::CXXDefaultArgExpr *expr) {
  Convert(expr->getExpr());
  return false;
}

bool Converter::VisitConstantExpr(clang::ConstantExpr *expr) {
  ScopedValue constant(constant_evaluated_,
                       constant_evaluated_ || expr->isImmediateInvocation());
  Convert(expr->getSubExpr());
  MarkFresh();
  return false;
}

bool Converter::VisitLambdaExpr(clang::LambdaExpr *expr) {
  auto decl = expr->getLambdaClass();
  if (decl->captures().empty() && !decl->isGenericLambda()) {
    ConvertCapturelessLambda(decl);
    return false;
  }
  StrCat("lambda!");
  PushParen paren(*this);
  if (decl->isGenericLambda()) {
    StrCat("Generic", token::kComma);
  }
  {
    PushBrace captures(*this);
    auto init = expr->capture_init_begin();
    for (auto field : decl->fields()) {
      ConvertLambdaCapture(field, *init++);
    }
  }
  ForEachLambdaCallOperator(decl, [&](clang::CXXMethodDecl *call_operator) {
    StrCat(token::kComma);
    ConvertLambdaClosure(decl, call_operator);
  });
  MarkFresh();
  return false;
}

void Converter::ConvertCapturelessLambda(const clang::CXXRecordDecl *decl) {
  assert(!decl->isGenericLambda());
  auto call_operator = decl->getLambdaCallOperator();
  auto proto = call_operator->getType()->castAs<clang::FunctionProtoType>();
  StrCat(std::format("FnPtr::<{}>::new", ConvertFunctionPointerType(proto)));
  PushParen paren(*this);
  ConvertLambdaClosure(decl, call_operator);
  MarkFresh();
}

void Converter::ConvertLambdaCapture(const clang::FieldDecl *field,
                                     clang::Expr *init) {
  StrCat(keyword::kLet, GetNamedDeclAsString(field), token::kColon);
  Convert(field->getType());
  StrCat(token::kAssign);
  ConvertVarInit(field->getType(), init);
  StrCat(token::kSemiColon);
}

void Converter::ConvertLambdaClosure(const clang::CXXRecordDecl *decl,
                                     clang::CXXMethodDecl *call_operator) {
  StrCat('|');
  if (UsesReturnSlot(call_operator->getReturnType())) {
    StrCat(GetReturnSlotParam(call_operator->getReturnType()));
  }
  ConvertParamList(call_operator->parameters(), call_operator->isVariadic());
  StrCat('|');
  ConvertFunctionReturnType(call_operator);
  PushBrace body(*this);
  std::optional<PushBrace> unsafe_brace;
  if (decl->captures().empty() && !decl->isGenericLambda()) {
    StrCat(keyword_unsafe_);
    unsafe_brace.emplace(*this);
  }
  EmitFunctionPreamble(call_operator);
  ScopedValue push_fn(curr_function_, call_operator);
  ScopedValue function_body(in_const_initializer_, false);
  ScopedValue runtime_body(constant_evaluated_, false);
  ConvertFunctionBody(curr_function_);
}

bool Converter::VisitImplicitValueInitExpr(clang::ImplicitValueInitExpr *expr) {
  if (auto *arr_ty = ctx_.getAsConstantArrayType(expr->getType())) {
    auto elem_ty = arr_ty->getElementType();
    if (elem_ty->isIntegerType() && !elem_ty->isEnumeralType()) {
      StrCat(std::format("[0; {}]", arr_ty->getSize().getZExtValue()));
    } else if (elem_ty->isMemberDataPointerType()) {
      StrCat(std::format("[{}; {}]", GetDefaultAsString(elem_ty),
                         arr_ty->getSize().getZExtValue()));
    } else if (elem_ty->isRecordType()) {
      StrCat(std::format("std::array::from_fn::<_, {}, _>(|_| {})",
                         arr_ty->getSize().getZExtValue(),
                         GetDefaultAsString(elem_ty)));
    } else {
      StrCat(
          std::format("std::array::from_fn::<_, {}, _>(|_| Default::default())",
                      arr_ty->getSize().getZExtValue()));
    }
    MarkFresh();
    return false;
  }

  EmitFresh(GetDefaultAsString(expr->getType()));
  return false;
}

bool Converter::VisitCXXScalarValueInitExpr(
    clang::CXXScalarValueInitExpr *expr) {
  EmitFresh(GetDefaultAsString(expr->getType()));
  return false;
}

bool Converter::ConvertSwitchCaseCondition(clang::SwitchCase *stmt) {
  clang::Stmt *cur = stmt;
  clang::SwitchCase *last = nullptr;
  bool first = true;

  while (auto *sc = clang::dyn_cast<clang::SwitchCase>(cur)) {
    if (auto *case_stmt = clang::dyn_cast<clang::CaseStmt>(sc)) {
      if (!first) {
        StrCat("|| __v == ");
      }
      Convert(case_stmt->getLHS());
    }
    last = sc;
    first = false;
    cur = sc->getSubStmt();
  }

  if (clang::isa<clang::CaseStmt>(last)) {
    StrCat(" => ");
  } else /* DefaultStmt */ {
    StrCat("_ => ");
  }
  return false;
}

void Converter::EmitSwitchArm(const SwitchArm &arm, bool is_default) {
  if (is_default) {
    StrCat("_ => ");
  } else {
    StrCat("__v if __v == ");
    ConvertSwitchCaseCondition(arm.head);
  }
  if (!arm.label.empty()) {
    StrCat(std::format("'{}: ", arm.label.str()));
  }
  StrCat(token::kOpenCurlyBracket);
  if (arm.cold) {
    StrCat("std::hint::cold_path();");
  }
  for (auto *t : arm.body) {
    Convert(t);
  }
  StrCat("},");
}

bool Converter::VisitSwitchStmt(clang::SwitchStmt *stmt) {
  auto *body = clang::dyn_cast<clang::CompoundStmt>(stmt->getBody());
  assert(body);
  auto arms = AnalyzeSwitchArms(body);

  bool needs_switch_macro = std::ranges::any_of(arms, [](const SwitchArm &arm) {
    return !arm.label.empty() || arm.has_fallthrough;
  });

  ScopedValue break_switch(break_label_, needs_switch_macro ? "" : "'switch");

  // The variables of the init statement and of the condition are only
  // visible in the switch.
  auto *cond_var = stmt->getConditionVariableDeclStmt();
  PushBrace scope(*this, stmt->getInit() || cond_var);
  Convert(stmt->getInit());
  Convert(cond_var);

  if (needs_switch_macro) {
    StrCat("switch!");
  } else {
    StrCat("'switch:");
  }

  PushParen switch_macro_paren(*this, needs_switch_macro);
  PushBrace switch_label_brace(*this, !needs_switch_macro);

  if (needs_switch_macro) {
    StrCat("match", ToString(stmt->getCond()));
  } else {
    StrCat(std::format("match {{ {} }}", ConvertRValue(stmt->getCond())));
  }

  PushBrace match_brace(*this);

  // switch! keeps source order for fallthrough and reorders only dispatch.
  const SwitchArm *default_arm = nullptr;
  for (const auto &arm : arms) {
    if (arm.is_default_case) {
      default_arm = &arm;
      if (!needs_switch_macro) {
        continue;
      }
    }
    EmitSwitchArm(arm, arm.is_default_case);
  }

  if (default_arm) {
    if (!needs_switch_macro) {
      EmitSwitchArm(*default_arm, /*is_default=*/true);
    }
  } else {
    StrCat(R"( _ => {})");
  }

  return false;
}

// TODO: right now defaults go into the constructor, but they should also be
// placed in the Default trait impl.
bool Converter::VisitCXXDefaultInitExpr(clang::CXXDefaultInitExpr *expr) {
  ForwardsStorage(expr, expr->getExpr());
  Convert(expr->getExpr());
  return false;
}

bool Converter::VisitPredefinedExpr(clang::PredefinedExpr *expr) {
  Convert(expr->getFunctionName());
  return false;
}

bool Converter::VisitClassTemplateDecl(clang::ClassTemplateDecl *decl) {
  for (auto decl : decl->specializations()) {
    if (IsLibraryOnlySpecialization(decl)) {
      continue;
    }
    VisitCXXRecordDecl(decl);
  }
  return false;
}

bool Converter::VisitCXXStdInitializerListExpr(
    clang::CXXStdInitializerListExpr *expr) {
  auto *backing = expr->getSubExpr();
  auto str = GetMappedAsString(expr, &backing, 1);
  ENSURE(!str.empty());
  EmitFresh(str);
  return false;
}

std::string Converter::GetArrayDefaultAsString(clang::QualType qual_type) {
  if (auto *array_type = clang::dyn_cast<clang::ConstantArrayType>(qual_type)) {
    auto size_as_string = GetNumAsString(array_type->getSize());
    auto element_type = array_type->getElementType();
    auto element_type_as_string = GetDefaultAsString(element_type);
    if (element_type->getAsRecordDecl() && !RecordDerivesCopy(element_type)) {
      return std::format("std::array::from_fn::<_, {}, _>(|_| {})",
                         size_as_string.c_str(), element_type_as_string);
    }
    return std::format("[{}; {}]", element_type_as_string,
                       size_as_string.c_str());
  }
  if (clang::isa<clang::IncompleteArrayType>(qual_type)) {
    return "[]";
  }
  return {};
}

std::string Converter::GetDefaultAsString(clang::QualType qual_type) {
  if (auto lambda = AsLambdaClass(qual_type);
      lambda && lambda->captures().empty()) {
    Buffer buf(*this);
    ConvertCapturelessLambda(lambda);
    return std::move(buf).str();
  }

  if (IsVaListType(qual_type)) {
    return "::std::ptr::null()";
  }

  if (auto arr = GetArrayDefaultAsString(qual_type); !arr.empty()) {
    return arr;
  }

  if (auto init = Mapper::MapInitializer(*this, qual_type); !init.empty()) {
    return init;
  }

  if (qual_type->isMemberDataPointerType()) {
    return "DataMemberPointer::null()";
  }

  if (qual_type->isPointerType()) {
    auto pointee = qual_type->getPointeeType();
    if (pointee->isFunctionType()) {
      return "None";
    }
    return pointee.isConstQualified() ? "std::ptr::null()"
                                      : "std::ptr::null_mut()";
  }

  if (auto *record = qual_type->getAsRecordDecl();
      record && IsUserDefinedDecl(record)) {
    auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(record);
    ENSURE((!cxx || !cxx->hasDefaultConstructor() ||
            HasValueDefaultConstructor(cxx)) &&
           "a default constructor that uses this constructs into storage");
    if (HasValueDefaultConstructor(record)) {
      return std::format("<{}>::default()",
                         ToString(qual_type.getUnqualifiedType()));
    }
    return std::format("{} {{ <{}>::zero_init() }}", keyword_unsafe_,
                       ToString(qual_type.getUnqualifiedType()));
  }

  return GetDefaultAsStringFallback(qual_type);
}

std::string Converter::GetDefaultAsStringFallback(clang::QualType qual_type) {
  qual_type = qual_type.getUnqualifiedType().getCanonicalType();

  if (auto record = qual_type->getAsRecordDecl()) {
    if (ctx_.getSourceManager().isInSystemHeader(record->getLocation()) &&
        qual_type.isPODType(ctx_)) {
      return std::format("unsafe {{ std::mem::zeroed::<{}>() }}",
                         ToString(qual_type));
    }
  }

  if (qual_type->isEnumeralType()) {
    return GetDefaultAsString(
        qual_type->castAs<clang::EnumType>()->getDecl()->getIntegerType());
  }

  return std::format("<{}>::default()", ToString(qual_type));
}

std::string Converter::ConvertVarDefaultInit(const clang::VarDecl *decl) {
  return GetDefaultAsString(decl->getType());
}

std::string Converter::ConvertVarZeroInit(const clang::VarDecl *decl) {
  return std::format("unsafe {{ <{}>::zero_init() }}",
                     ToString(decl->getType()));
}

std::string
Converter::GetOverloadedFunctionName(const clang::CXXMethodDecl *decl) {
  auto name = GetFunctionBaseName(decl);
  if (auto *conversion = clang::dyn_cast<clang::CXXConversionDecl>(decl)) {
    name = GetConversionName(conversion);
  }
  name += std::format("_{}", GetMethodIndex(decl));

  if (const auto *targs = decl->getTemplateSpecializationArgs()) {
    std::vector<clang::TemplateArgument> args;
    for (const auto &arg : targs->asArray()) {
      if (arg.getKind() == clang::TemplateArgument::Pack) {
        args.insert(args.end(), arg.pack_begin(), arg.pack_end());
      } else {
        args.push_back(arg);
      }
    }
    for (const auto &arg : args) {
      name += '_';
      switch (arg.getKind()) {
      case clang::TemplateArgument::Type:
        name += Printer::ToRustName(
            arg.getAsType().getCanonicalType().getAsString());
        break;
      case clang::TemplateArgument::Integral:
        name += Printer::ToRustName(
            std::string(GetNumAsString(arg.getAsIntegral())));
        break;
      default:
        name += "targ";
        break;
      }
    }
  }

  ToIdentifier(name);
  return name;
}

std::string Converter::GetRecordName(const clang::NamedDecl *decl) const {
  auto ID = GetID(decl);
  if (auto it = inner_structs_.find(ID); it != inner_structs_.end()) {
    return it->second;
  }
  return Printer::ToRustName(
      Printer::ToString(ctx_, GetTypeForDecl(ctx_, decl)));
}

std::vector<const char *>
Converter::GetStructAttributes(const clang::RecordDecl *decl) {
  if (decl->isUnion()) {
    std::vector<const char *> union_attrs = {"Copy", "Clone", "VaArg",
                                             "CppRecord"};
    AddSpecialMemberDerives(decl, union_attrs);
    return union_attrs;
  }

  std::vector<const char *> struct_attrs;

  bool clones =
      HasDefaultedCopyConstructor(decl) && !HasUserCopyConstructor(decl);
  if (clones && RecordHasCopyableFields(decl)) {
    struct_attrs.emplace_back("Copy");
  }

  if (clones) {
    struct_attrs.emplace_back("Clone");
  }

  if (RecordImplementsClone(decl) && !HasUserCopyConstructor(decl)) {
    struct_attrs.emplace_back("VaArg");
  }
  struct_attrs.emplace_back("CppRecord");

  AddSpecialMemberDerives(decl, struct_attrs);

  return struct_attrs;
}

std::string Converter::GetUnsafeTypeAsString(clang::QualType qual_type) const {
  std::string type_as_string;
  Converter converter(type_as_string, ctx_);
  converter.Convert(qual_type);
  return std::string(Trim(type_as_string));
}

void Converter::ConvertVarInit(clang::QualType qual_type, clang::Expr *expr) {
  // The temporaries of the initializer of a reference end after the
  // reference is made to the object, which outlives them.
  if (auto *cleanups = clang::dyn_cast<clang::ExprWithCleanups>(expr);
      cleanups && qual_type->isReferenceType()) {
    ConvertFullExpression(
        [&] { ConvertVarInit(qual_type, cleanups->getSubExpr()); });
    return;
  }
  if (qual_type->isFunctionReferenceType()) {
    PushExprKind push(*this, ExprKind::AddrOf);
    ScopedPush init_type(curr_init_type_, qual_type);
    Convert(expr);
    return;
  }
  if (qual_type->isReferenceType() && !IsReferenceType(expr)) {
    // A reference to a temporary is a pointer to the temporary's owner.
    auto *temp = expr->IgnoreImpCasts();
    if (IsExtendedTemporary(temp)) {
      PushExprKind push(*this, ExprKind::AddrOf);
      Convert(temp);
      return;
    }
    if (llvm::isa<clang::MaterializeTemporaryExpr>(temp)) {
      StrCat(CreateTemporary(expr, qual_type).Expression());
      return;
    }
    auto *inner = expr->IgnoreParenImpCasts();
    auto *assign = clang::dyn_cast<clang::BinaryOperator>(inner);
    auto *opcall = clang::dyn_cast<clang::CXXOperatorCallExpr>(inner);
    if (inner->isLValue() &&
        (clang::isa<clang::ConditionalOperator>(inner) ||
         (assign && assign->isAssignmentOp()) ||
         (opcall && opcall->getOperator() == clang::OO_Equal &&
          !IsUserOperatorCall(opcall)))) {
      PushExprKind push(*this, ExprKind::AddrOf);
      Convert(inner);
      return;
    }
    StrCat(token::kRef);
    if (IsMut(qual_type)) {
      StrCat(keyword_mut_);
    }
  }
  PushExprKind push(*this,
                    IsReferenceType(expr) || qual_type->isFunctionPointerType()
                        ? ExprKind::AddrOf
                    : qual_type->isReferenceType() ? ExprKind::LValue
                                                   : ExprKind::FreshRValue);
  ScopedPush init_type(curr_init_type_, qual_type);
  Convert(expr, qual_type);
}

void Converter::ConvertUnsignedArithOperand(clang::Expr *expr,
                                            clang::QualType type) {
  bool needs_cast =
      (expr->isIntegerConstantExpr(ctx_) &&
       !clang::isa<clang::ImplicitCastExpr>(expr)) ||
      Mapper::Map(*this, expr->getType()) != Mapper::Map(*this, type);
  PushParen paren(*this, needs_cast);
  Convert(expr);
  if (needs_cast) {
    ConvertCast(type);
  }
}

void Converter::ConvertEqualsNullPtr(clang::Expr *expr) {
  StrCat('(');
  Convert(expr);
  EmitFresh(expr->getType()->isFunctionPointerType() ? ").is_none()"
                                                     : ").is_null()");
}

void Converter::ConvertPointerSubscript(clang::ArraySubscriptExpr *expr) {
  bool deref = !isAddrOf();
  PushParen paren(*this, deref);
  if (deref) {
    StrCat(token::kStar);
  }
  ConvertPointerOffset(expr->getBase(), expr->getIdx());
}

void Converter::ConvertPointerOffset(clang::Expr *base, clang::Expr *idx,
                                     bool is_addition) {
  Convert(base);
  StrCat(token::kDot, "offset");
  PushParen outer(*this);
  if (!is_addition) {
    StrCat(token::kMinus);
  }
  PushParen neg_paren(*this, !is_addition);
  {
    PushParen inner(*this);
    PushExprKind push(*this, ExprKind::RValue);
    Convert(idx);
  }
  StrCat(keyword::kAs, "isize");
  MarkFresh();
}

static bool IsFlexibleArrayMemberAccess(clang::ASTContext &ctx,
                                        clang::Expr *array) {
  return array->isFlexibleArrayMemberLike(
      ctx, clang::LangOptions::StrictFlexArraysLevelKind::OneZeroOrIncomplete,
      /*IgnoreTemplateOrMacroSubstitution=*/true);
}

void Converter::EmitFlexibleArrayElementPtr(clang::Expr *array,
                                            clang::Expr *idx, bool is_mut) {
  {
    ScopedValue no_autoref(autoref_mut_, std::nullopt);
    Convert(array);
  }
  StrCat(is_mut ? ".as_mut_ptr()" : ".as_ptr()", ".add");
  {
    PushParen call(*this);
    {
      PushParen paren(*this);
      Convert(idx);
    }
    StrCat(keyword::kAs, "usize");
  }
}

void Converter::ConvertArraySubscript(clang::Expr *base, clang::Expr *idx,
                                      clang::QualType type) {
  if (auto inner = base->IgnoreImplicit()) {
    if (inner->getType()->isArrayType() &&
        IsFlexibleArrayMemberAccess(ctx_, inner)) {
      PushParen outer(*this);
      StrCat(token::kStar);
      EmitFlexibleArrayElementPtr(inner, idx,
                                  !inner->getType().isConstQualified());
      return;
    }
  }
  std::optional<PushExprKind> place;
  if (isAddrOf()) {
    StrCat(token::kRef, type.isConstQualified() ? "" : keyword_mut_);
    place.emplace(*this, ExprKind::LValue);
  }
  Convert(base->IgnoreImpCasts());
  ScopedValue no_autoref(autoref_mut_, std::nullopt);
  PushBracket bracket(*this);
  {
    PushParen paren(*this);
    Convert(idx);
  }

  if (Mapper::Map(*this, idx->getType()) != "usize") {
    StrCat(keyword::kAs, "usize");
  }
  // The element is a place, whatever the index is.
  SetValueFreshness(type);
}

void Converter::ConvertAssignment(clang::Expr *lhs, clang::Expr *rhs,
                                  std::string_view assign_operator) {
  std::string lhs_as_string;
  {
    ScopedPush init_type(curr_init_type_, lhs->getType());
    lhs_as_string = ConvertLValue(lhs);
  }
  auto rhs_as_string = ConvertFreshRValue(rhs, lhs->getType());

  PushBrace brace(*this, !isVoid());

  StrCat(lhs_as_string, assign_operator, rhs_as_string);
  if (!isVoid()) {
    StrCat(token::kSemiColon,
           isAddrOf() ? ToString(lhs) : ConvertFreshRValue(lhs));
  }
}

void Converter::ConvertFunctionParameters(clang::FunctionDecl *decl) {
  if (UsesReturnSlot(decl->getReturnType())) {
    StrCat(GetReturnSlotParam(decl->getReturnType()));
  }
  if (clang::isa<clang::CXXConstructorDecl>(decl) && GetInitMethod(decl)) {
    ScopedValue in_formals(in_function_formals_, true);
    for (auto *param : DefinitionParameters(decl)) {
      auto name = GetNamedDeclAsString(param);
      auto type = GetConvertedVarType(param);
      bool is_mut =
          NeedsMut(param, type, name) && !UsesPointerMarker(param->getType());
      StrCat(std::format("{}{}: {},", is_mut ? "mut " : "", name,
                         GetConstructorArgType(param)));
    }
    return;
  }
  if (auto *source = GetCopyOrMoveSource(decl)) {
    StrCat(std::format("{}: {},", GetNamedDeclAsString(source),
                       GetReferenceMarkerAsString(source->getType())));
    return;
  }
  ConvertParamList(DefinitionParameters(decl), decl->isVariadic());
}

void Converter::EmitFunctionPreamble(clang::FunctionDecl *decl) {
  for (auto *param : DefinitionParameters(decl)) {
    if (UsesReturnSlot(param->getType())) {
      auto name = GetNamedDeclAsString(param);
      StrCat(std::format(
          "let {} = {};", name,
          GetReferredObjectPointer(name, GetConvertedVarType(param))));
    }
  }
  if (!GetMethodTrait(decl) && !GetInitMethod(decl)) {
    return;
  }
  if (auto *source = GetCopyOrMoveSource(decl);
      source && !clang::isa<clang::CXXConstructorDecl>(decl)) {
    auto name = GetNamedDeclAsString(source);
    StrCat(std::format("let {} = {};", name,
                       GetReferredObjectPointer(name, source->getType())));
  }
  if (clang::isa<clang::CXXConstructorDecl>(decl)) {
    for (auto *param : DefinitionParameters(decl)) {
      auto type = param->getType();
      auto name = GetNamedDeclAsString(param);
      if (IsReferenceToObject(type)) {
        StrCat(std::format("let {} = {};", name,
                           GetReferredObjectPointer(name, type)));
      } else if (UsesPointerMarker(type)) {
        bool is_mut = NeedsMut(param, GetConvertedVarType(param), name);
        StrCat(std::format("let {}{} = {};", is_mut ? "mut " : "", name,
                           GetReferredObjectPointer(name, type)));
      }
    }
  }
}

std::string Converter::GetReferredObjectPointer(std::string_view reference,
                                                clang::QualType type) {
  return std::format("({}.as_ptr() as {})", reference,
                     ToString(ctx_.getPointerType(type->getPointeeType())));
}

void Converter::ConvertParamList(llvm::ArrayRef<clang::ParmVarDecl *> params,
                                 bool is_variadic) {
  ScopedValue in_formals(in_function_formals_, true);
  for (auto *param : params) {
    ConvertVarDeclSkipInit(param);
    StrCat(token::kComma);
  }
  if (is_variadic) {
    StrCat("__args: Box<[VaArg]>", token::kComma);
  }
}

void Converter::ConvertFunctionReturnType(clang::FunctionDecl *decl) {
  auto return_type = decl->getReturnType();
  if (!return_type->isVoidType() && !UsesReturnSlot(return_type)) {
    StrCat(token::kArrow);
    Convert(return_type);
  }
}

void Converter::ConvertFunctionMain(const clang::FunctionDecl *decl) {
  if (decl->getNumParams() != 0U) {
    StrCat(R"(
pub fn main() {
    let mut args: Vec<Vec<u8>> = std::env::args().map(|arg| arg.as_bytes().to_vec()).collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args.iter().map(|arg| arg.as_ptr() as *mut libc::c_char).collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
})");
  } else {
    StrCat("pub fn main() { unsafe { __cpp2rust_init_globals(); "
           "libcc2rs::cpp2rust_exit(main_0() as i32); } }");
  }
}

void Converter::ConvertAbstractClass(clang::CXXRecordDecl *decl) {
  auto trait_name = GetRecordName(decl);
  auto access_specifier_as_string = AccessSpecifierAsString(decl->getAccess());
  auto signature = std::format("{} {} trait {}", access_specifier_as_string,
                               keyword_unsafe_, trait_name);
  auto predicate = [](auto *method) {
    return !method->isImplicit() &&
           !clang::isa<clang::CXXDestructorDecl>(method);
  };
  ConvertCXXMethodDecls(decl, signature, predicate);
}

void Converter::ConvertCXXMethodDecls(
    const clang::CXXRecordDecl *decl, const std::string_view signature,
    bool (*predicate)(clang::CXXMethodDecl *)) {
  bool first = true;
  auto convert_method = [&](clang::CXXMethodDecl *method) {
    if (predicate(method) && !GetMethodTrait(method)) {
      if (first) {
        StrCat(signature, token::kOpenCurlyBracket);
        first = false;
      }
      VisitCXXMethodDecl(method);
    }
  };
  ForEachMethod(decl, convert_method);
  if (!first) {
    StrCat(token::kCloseCurlyBracket);
  }
}

Converter::DeferredBlock &
Converter::VirtualMethodsFor(const clang::CXXRecordDecl *decl) {
  return DeferredImpl(
      std::format("{} impl {} for {}", keyword_unsafe_,
                  GetUnsafeTypeAsString(decl->bases_begin()->getType()),
                  GetRecordName(decl)));
}

void Converter::ConvertVirtualMethods(clang::CXXRecordDecl *decl) {
  if (decl->bases_begin() == decl->bases_end()) {
    return;
  }
  bool any = false;
  Buffer buf(*this);
  for (auto *method : decl->methods()) {
    if (!method->isImplicit() && method->isVirtual() &&
        !GetRecordTrait(method)) {
      any = true;
      VisitCXXMethodDecl(method);
    }
  }
  auto body = std::move(buf).str();
  if (!any) {
    return;
  }
  VirtualMethodsFor(decl).body += body;
}

bool Converter::ConvertOutOfLineVirtualMethod(clang::CXXMethodDecl *decl) {
  auto *record = decl->getParent();
  if (record->bases_begin() == record->bases_end()) {
    return false;
  }
  Buffer buf(*this);
  auto emitted = ConvertCXXMethodDecl(decl);
  VirtualMethodsFor(record).body += std::move(buf).str();
  return emitted;
}

void Converter::EmitOperatorTraits(const clang::CXXRecordDecl *decl) {
  ScopedValue no_function(curr_function_, nullptr);
  const auto &operators = GetRecordOperators(GetSema(), decl);
  std::vector<const OperatorTrait *> traits;
  for (const auto *trait : kRelationalComparisonTraits) {
    if (operators.self.Has(*trait)) {
      traits.push_back(trait);
    }
  }
  if (ModelsThreeWayComparable(ctx_, operators.self)) {
    traits.push_back(&kThreeWayComparable);
  }
  for (std::span<const OperatorTrait> trait_list :
       {std::span<const OperatorTrait>(kUnaryOperatorTraits),
        std::span<const OperatorTrait>(kBinaryOperatorTraits)}) {
    for (const auto &trait : trait_list) {
      if (operators.self.Has(trait)) {
        traits.push_back(&trait);
      }
    }
  }
  EmitOperators(traits, operators.self);
  EmitDeclaredOperators(operators.self);
  clang::QualType self = ctx_.getCanonicalTagType(decl);
  for (const auto &[other, forward, reverse] : operators.others) {
    auto *other_record = other->getAsCXXRecordDecl();
    bool other_emits_reverse =
        other_record && IsUserDefinedDecl(other_record) &&
        llvm::is_contained(GetOperatorOperandTypes(other_record), self);
    std::vector<const OperatorTrait *> forward_traits;
    std::vector<const OperatorTrait *> reverse_traits;
    auto add = [&](const OperatorTrait *trait) {
      if (forward.Has(*trait)) {
        forward_traits.push_back(trait);
      }
      if (!other_emits_reverse && reverse.Has(*trait)) {
        reverse_traits.push_back(trait);
      }
    };
    for (const auto *trait : kRelationalComparisonTraits) {
      add(trait);
    }
    for (const auto &trait : kBinaryOperatorTraits) {
      add(&trait);
    }
    EmitOperators(forward_traits, forward);
    EmitOperators(reverse_traits, reverse);
    EmitDeclaredOperators(forward);
    if (!other_emits_reverse) {
      EmitDeclaredOperators(reverse);
    }
  }
}

void Converter::EmitOperatorsHead(const Operators &operators) {
  StrCat("operators!(", GetUnboxedTypeAsString(operators.lhs_type),
         token::kComma);
  if (operators.rhs_type != operators.lhs_type) {
    StrCat(GetUnboxedTypeAsString(operators.rhs_type), token::kComma);
  }
}

void Converter::EmitOperators(std::span<const OperatorTrait *const> traits,
                              const Operators &operators) {
  if (traits.empty()) {
    return;
  }
  EmitOperatorsHead(operators);
  for (const auto *trait : traits) {
    auto test = operators.tests.find(trait);
    DeclaredOperator op{
        trait, trait->is_mutable ? operators.mutable_lhs : operators.lhs,
        operators.rhs, operators.exprs.at(trait),
        test == operators.tests.end() ? nullptr : test->second};
    if (trait->is_comparison) {
      EmitComparison(op, false);
    } else {
      EmitOperator(op, false);
    }
  }
  StrCat(token::kCloseParen, token::kSemiColon);
}

void Converter::EmitDeclaredOperators(const Operators &operators) {
  for (const auto &op : operators.declared) {
    ScopedValue parameter_objects(operator_parameter_objects_, {});
    if (op.lhs_parameter_object) {
      operator_parameter_objects_.insert(op.lhs);
    }
    if (op.rhs_parameter_object) {
      operator_parameter_objects_.insert(op.rhs);
    }
    EmitOperatorsHead(operators);
    if (op.trait->is_comparison) {
      EmitComparison(op, true);
    } else {
      EmitOperator(op, true);
    }
    StrCat(token::kCloseParen, token::kSemiColon);
  }
}

const clang::VarDecl *
Converter::GetOperatorParameterObject(const clang::Expr *arg) const {
  auto *construct =
      clang::dyn_cast<clang::CXXConstructExpr>(arg->IgnoreImplicit());
  if (!construct || !construct->getConstructor()->isCopyOrMoveConstructor()) {
    return nullptr;
  }
  auto *ref = clang::dyn_cast<clang::DeclRefExpr>(
      construct->getArg(0)->IgnoreImplicit());
  auto *var = ref ? clang::dyn_cast<clang::VarDecl>(ref->getDecl()) : nullptr;
  return var && operator_parameter_objects_.contains(var) ? var : nullptr;
}

std::string Converter::GetOperandAsString(const clang::VarDecl *operand,
                                          bool typed, bool parameter_object) {
  auto name = GetNamedDeclAsString(operand);
  if (!typed) {
    return name;
  }
  return std::format(
      "{}: {}", name,
      parameter_object
          ? GetParameterObjectType(operand->getType().getNonReferenceType())
          : GetReferenceMarkerAsString(operand->getType()));
}

void Converter::EmitComparison(const DeclaredOperator &op, bool typed) {
  const auto &trait = *op.trait;
  auto *expr = op.expr;
  auto type = ctx_.getReferenceQualifiedType(expr);
  auto lhs = GetOperandAsString(op.lhs, typed, op.lhs_parameter_object);
  auto rhs = GetOperandAsString(op.rhs, typed, op.rhs_parameter_object);
  if (!trait.has_test) {
    assert(!type->isReferenceType() && !UsesReturnSlot(type));
    StrCat(trait.name, "=", std::format("|{}, {}|", lhs, rhs), token::kArrow,
           GetUnboxedTypeAsString(type.getUnqualifiedType()));
    EmitOperatorBody([&] {
      HoistMaterializedTempBindings hoist_temps(*this);
      ConvertVarInit(type, expr);
    });
    StrCat(token::kComma);
    return;
  }
  if (!type->isBooleanType()) {
    StrCat(trait.name, "=", std::format("|__return, {}, {}|", lhs, rhs),
           token::kArrow, GetOperatorResultAsString(type));
    EmitOperatorBody([&] { InitializeReturnSlot(type, expr); });
    StrCat(token::kComma);
  }
  StrCat(std::format("is_{}", trait.name), "=",
         std::format("|{}, {}|", lhs, rhs));
  EmitOperatorBody([&] {
    HoistMaterializedTempBindings hoist_temps(*this);
    ConvertVarInit(ctx_.BoolTy, op.test);
  });
  StrCat(token::kComma);
}

void Converter::EmitOperator(const DeclaredOperator &op, bool typed) {
  const auto &trait = *op.trait;
  auto *expr = op.expr;
  auto type = ctx_.getReferenceQualifiedType(expr);
  std::string params =
      GetOperandAsString(op.lhs, typed, op.lhs_parameter_object);
  if (trait.form == OperatorForm::kBinary ||
      trait.form == OperatorForm::kSubscript) {
    params += std::format(
        ", {}", GetOperandAsString(op.rhs, typed, op.rhs_parameter_object));
  }
  if (trait.is_slot) {
    params = std::format("__return, {}", params);
  }
  StrCat(trait.name, "=", std::format("|{}|", params), token::kArrow,
         GetOperatorResultAsString(type));
  EmitOperatorBody([&] {
    if (trait.is_slot) {
      InitializeReturnSlot(type, expr);
      return;
    }
    HoistMaterializedTempBindings hoist_temps(*this);
    if (type->isVoidType()) {
      Convert(expr);
      return;
    }
    PushParen paren(*this, type->isReferenceType());
    if (type->isReferenceType()) {
      StrCat(GetReferenceMarker(type->isRValueReferenceType()), "::bind");
    }
    PushParen bind(*this, type->isReferenceType());
    ConvertVarInit(type, expr);
  });
  StrCat(token::kComma);
}

std::string Converter::GetOperatorResultAsString(clang::QualType type) {
  if (type->isReferenceType()) {
    return GetReferenceMarkerAsString(type);
  }
  if (type->isVoidType()) {
    return "()";
  }
  return GetUnboxedTypeAsString(type.getUnqualifiedType());
}

void Converter::EmitOperatorBody(llvm::function_ref<void()> body) {
  PushBrace brace(*this);
  PushExprKind push(*this, ExprKind::Void);
  ConvertFullExpression(body);
}

void Converter::AddSpecialMemberDerives(const clang::RecordDecl *decl,
                                        std::vector<const char *> &attrs) {
  auto implements = [&](const RecordTrait *trait) {
    return ImplementsRecordTrait(decl, *trait);
  };
  auto derive = [&](const RecordTrait &trait,
                    std::initializer_list<const RecordTrait *> provided) {
    attrs.emplace_back(trait.name);
    for (const auto *provided_trait : provided) {
      converted_record_traits_.emplace(GetRecordName(decl),
                                       provided_trait->name);
    }
  };
  bool trivial_default = IsTriviallyDefaultConstructible(decl);
  bool trivially_copyable = RecordDerivesTriviallyCopyable(decl);
  if (trivial_default && !trivially_copyable) {
    attrs.emplace_back(kTriviallyDefaultConstructible.name);
  }
  bool derives_default = !trivial_default &&
                         !implements(&kDefaultConstructible) &&
                         !GetConvertedDefaultConstructor(decl);
  bool derives_destructible =
      !implements(&kDestructible) && !trivially_copyable;
  if (derives_default && derives_destructible) {
    attrs.emplace_back(kDefaultInitializable.name);
  } else if (derives_default) {
    attrs.emplace_back(kDefaultConstructible.name);
  } else if (derives_destructible) {
    attrs.emplace_back(kDestructible.name);
  }
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
      derives_destructible && cxx && cxx->hasTrivialDestructor()) {
    attrs.emplace_back(kTriviallyDestructible.name);
  }
  if (!GetDerivedCopyOrMoves(decl).empty()) {
    attrs.emplace_back(kMemberwise.name);
  }
  const RecordTrait *copy[] = {&kCopyConstructible, &kCopyAssignable};
  const RecordTrait *move[] = {&kMoveConstructible, &kMoveAssignable};
  if (trivially_copyable) {
    // A trivial class is also trivially default constructible.
    derive(trivial_default ? kTrivial : kTriviallyCopyable,
           {&kCopyConstructible, &kCopyAssignable, &kMoveConstructible,
            &kMoveAssignable, &kSwappable, &kDestructible});
    return;
  }
  // The derived copy members copy with Clone.
  bool copies = decl->isUnion() ||
                (RecordImplementsClone(decl) && !HasUserCopyConstructor(decl));
  bool writes_move = llvm::any_of(move, implements);
  if (copies && !writes_move && llvm::none_of(copy, implements)) {
    derive(kCopyable, {&kCopyConstructible, &kCopyAssignable,
                       &kMoveConstructible, &kMoveAssignable, &kSwappable});
    return;
  }
  if (copies) {
    for (const auto *trait : copy) {
      if (!implements(trait)) {
        derive(*trait, {trait});
      }
    }
  }
  if (!writes_move && copies) {
    derive(kMovable, {&kMoveConstructible, &kMoveAssignable, &kSwappable});
    return;
  }
  // A move member that the record doesn't write moves by copying.
  bool swaps = true;
  for (size_t i = 0; i < std::size(copy); ++i) {
    if (implements(move[i])) {
      continue;
    }
    if (copies || implements(copy[i])) {
      derive(*move[i], {move[i]});
    } else {
      swaps = false;
    }
  }
  if (swaps) {
    derive(kSwappable, {&kSwappable});
  }
}

bool Converter::RecordDerivesTriviallyCopyable(const clang::RecordDecl *decl) {
  return (decl->isUnion() || RecordImplementsClone(decl)) &&
         IsTriviallyCopyable(decl);
}

bool Converter::RecordImplementsClone(const clang::RecordDecl *decl) {
  return HasDefaultedCopyConstructor(decl) ||
         GetUserDefinedCopyConstructor(decl) != nullptr;
}

void Converter::AddDefaultTrait(const clang::RecordDecl *decl) {
  auto *default_ctor = GetConvertedDefaultConstructor(decl);
  if (default_ctor && !GetRecordTrait(default_ctor)) {
    AddDefaultConstructibleTrait(clang::cast<clang::CXXRecordDecl>(decl),
                                 default_ctor);
  }
  if (default_ctor && !IsTriviallyDefaultConstructible(decl) &&
      HasValueDefaultConstructor(decl)) {
    StrCat(keyword::kImpl, "Default for", GetRecordName(decl));
    PushBrace impl_brace(*this);
    StrCat("fn default() -> Self");
    PushBrace fn_brace(*this);
    StrCat(keyword_unsafe_);
    PushBrace unsafe_brace(*this);
    ConvertDefaultValue(clang::cast<clang::CXXRecordDecl>(decl), default_ctor);
  }
}

void Converter::ConvertDefaultValue(const clang::CXXRecordDecl *decl,
                                    const clang::CXXConstructorDecl *ctor) {
  auto *definition =
      clang::cast<clang::CXXConstructorDecl>(ctor->getDefinition());
  StrCat(GetRecordName(decl));
  PushBrace brace(*this);
  for (const auto *field : decl->fields()) {
    StrCat(GetNamedDeclAsString(field), token::kColon);
    ConvertFieldInit(field, GetFieldInitializer(definition, field));
    StrCat(token::kComma);
  }
}

std::vector<const char *>
Converter::GetTrueTypeTraits(const clang::RecordDecl *decl) {
  auto type = ctx_.getCanonicalTagType(decl);
  std::vector<const char *> attributes;
  if (EvaluateTypeTrait(GetSema(), clang::TT_IsNothrowConstructible,
                        {type, ctx_.getRValueReferenceType(type)})) {
    attributes.push_back("is_nothrow_move_constructible");
  }
  if (auto *record = clang::dyn_cast<clang::CXXRecordDecl>(decl);
      record && ModelsThreeWayComparable(
                    ctx_, GetRecordOperators(GetSema(), record).self)) {
    attributes.push_back("is_three_way_comparable");
  }
  return attributes;
}

void Converter::AddDefaultConstructibleTrait(const clang::CXXRecordDecl *decl,
                                             clang::CXXConstructorDecl *ctor) {
  const auto &spelling = GetRecordTraitSpelling(kDefaultConstructible);
  auto record = GetRecordName(decl);
  StrCat(keyword::kImpl, spelling.constructor, "for", record);
  {
    PushBrace impl_brace(*this);
    StrCat(spelling.signature);
    PushBrace fn_brace(*this);
    ConstructInPlace(MakeDefaultConstructExpr(ctx_, decl, ctor),
                     spelling.receiver);
  }
}

void Converter::ConvertFieldInit(const clang::FieldDecl *field,
                                 clang::Expr *init) {
  if (init) {
    ConvertVarInit(field->getType(), init);
  } else {
    StrCat(GetDefaultAsString(field->getType()));
  }
}

void Converter::EmitByteSizeAttr(const clang::RecordDecl *decl) {}

void Converter::ConvertUnsignedArithBinaryOperator(clang::BinaryOperator *op,
                                                   clang::Expr *expr,
                                                   std::string_view value) {
  StrCat(token::kDot);
  auto opcode = op->getOpcode();
  switch (opcode) {
  case clang::BinaryOperator::Opcode::BO_Add:
  case clang::BinaryOperator::Opcode::BO_AddAssign:
    StrCat("wrapping_add");
    break;
  case clang::BinaryOperator::Opcode::BO_Sub:
  case clang::BinaryOperator::Opcode::BO_SubAssign:
    StrCat("wrapping_sub");
    break;
  case clang::BinaryOperator::Opcode::BO_Mul:
  case clang::BinaryOperator::Opcode::BO_MulAssign:
    StrCat("wrapping_mul");
    break;
  case clang::BinaryOperator::Opcode::BO_Div:
  case clang::BinaryOperator::Opcode::BO_DivAssign:
    StrCat("wrapping_div");
    break;
  case clang::BinaryOperator::Opcode::BO_Rem:
  case clang::BinaryOperator::Opcode::BO_RemAssign:
    StrCat("wrapping_rem");
    break;
  default:
    // FIXME: improve error handling
    llvm::errs() << "unsupported unsigned binary operator: " << opcode << '\n';
    op->dump();
    assert(0);
  }
  PushParen paren(*this);

  auto type = op->getType();
  bool is_pointer_plus_integer_op = false;

  if (auto *assign = llvm::dyn_cast<clang::CompoundAssignOperator>(op)) {
    if (op->getLHS()->getType()->isPointerType() &&
        op->getRHS()->getType()->isIntegralOrEnumerationType()) {
      type = op->getRHS()->getType();
      is_pointer_plus_integer_op = true;
    } else {
      type = assign->getComputationResultType();
    }
  }
  if (value.empty()) {
    ConvertUnsignedArithOperand(expr, type);
  } else {
    StrCat(ConvertScalarCast(std::string(value), expr->getType(), type));
  }
  if (is_pointer_plus_integer_op) {
    StrCat("as usize");
  }
}

void Converter::ConvertAddrOf(clang::Expr *expr, clang::QualType pointer_type) {
  assert(pointer_type->isPointerType());
  if (auto ase =
          clang::dyn_cast<clang::ArraySubscriptExpr>(expr->IgnoreParens())) {
    auto base = ase->getBase();
    auto inner = base->IgnoreImplicit();
    if (base->IgnoreCasts()->getType()->isArrayType() &&
        IsFlexibleArrayMemberAccess(ctx_, inner)) {
      EmitFlexibleArrayElementPtr(
          inner, ase->getIdx(),
          !pointer_type->getPointeeType().isConstQualified());
      MarkFresh();
      return;
    }
  }
  auto *cond =
      clang::dyn_cast<clang::ConditionalOperator>(expr->IgnoreParens());
  if (IsReferenceType(expr) || pointer_type->isFunctionPointerType() ||
      (cond && cond->isLValue())) {
    PushExprKind push(*this, ExprKind::AddrOf);
    Convert(expr);
  } else {
    bool is_const = pointer_type->getPointeeType().isConstQualified();
    if (IsGlobalVar(expr)) {
      StrCat("&raw", is_const ? keyword::kConst : keyword_mut_);
    } else {
      StrCat(token::kRef, is_const ? "" : keyword_mut_);
    }
    PushExprKind push(*this, ExprKind::LValue);
    Convert(expr);
    ConvertCast(pointer_type);
    MarkFresh();
  }
}

void Converter::ConvertMemberPtr(clang::UnaryOperator *expr) {
  if (!expr->getType()->isMemberDataPointerType()) {
    llvm::report_fatal_error("pointers to member functions are not supported");
  }
  auto *ref = clang::cast<clang::DeclRefExpr>(expr->getSubExpr());
  EmitFresh(GetMemberPtrAsString(ref->getDecl()));
}

std::string Converter::GetMemberPtrAsString(const clang::ValueDecl *member) {
  std::vector<std::string> offsets;
  for (auto *field : GetFieldPath(member)) {
    if (field->getParent()->isUnion()) {
      continue;
    }
    offsets.push_back(GetFieldOffsetAsString(field));
  }
  if (offsets.empty()) {
    return "DataMemberPointer::from_offset(0)";
  }
  if (offsets.size() == 1) {
    return std::format("DataMemberPointer::from_offset({} as isize)",
                       offsets.front());
  }
  std::string sum;
  for (const auto &offset : offsets) {
    if (!sum.empty()) {
      sum += " + ";
    }
    sum += offset;
  }
  return std::format("DataMemberPointer::from_offset(({}) as isize)", sum);
}

std::string Converter::GetFieldOffsetAsString(const clang::FieldDecl *field) {
  return std::format("::std::mem::offset_of!({}, {})",
                     GetRecordName(field->getParent()),
                     GetNamedDeclAsString(field));
}

void Converter::ConvertMemberPtrAccess(clang::BinaryOperator *expr) {
  auto object = ConvertMemberPtrObject(expr);
  auto member = ConvertRValue(expr->getRHS());
  auto ptr = GetMemberOfObjectAsString(std::move(object), std::move(member),
                                       expr->getType());
  if (isAddrOf()) {
    EmitFresh(ptr);
    return;
  }
  EmitPointee(std::move(ptr), expr->getType(), /*fresh=*/true);
}

std::string Converter::ConvertMemberPtrObject(clang::BinaryOperator *expr) {
  auto *object = expr->getLHS();
  if (expr->getOpcode() == clang::BO_PtrMemI) {
    return std::format("({})", ConvertRValue(object));
  }
  Buffer buf(*this);
  {
    PushParen paren(*this);
    ConvertAddrOf(object, ctx_.getPointerType(object->getType()));
  }
  return std::move(buf).str();
}

std::string Converter::GetMemberOfObjectAsString(std::string object,
                                                 std::string member,
                                                 clang::QualType type) {
  return std::format("{}.wrapping_byte_offset(({}).offset()).cast::<{}>()",
                     object, member, ToString(type));
}

void Converter::EmitDeref(std::string inner, clang::QualType pointee_type) {
  auto wrap = std::exchange(autoref_mut_, std::nullopt);
  PushParen outer(*this, wrap.has_value());
  if (wrap) {
    StrCat(*wrap ? "&mut" : "&");
  }
  PushParen paren(*this);
  StrCat(GetPointerDerefPrefix(pointee_type), std::move(inner));
  SetValueFreshness(pointee_type);
}

void Converter::EmitPointee(std::string ptr, clang::QualType pointee_type,
                            bool fresh) {
  EmitDeref(std::move(ptr), pointee_type);
}

void Converter::ConvertDeref(clang::Expr *expr) {
  if (isAddrOf()) {
    Convert(expr);
  } else {
    EmitDeref(ToString(expr), expr->getType()->getPointeeType());
  }
}

void Converter::ConvertArrow(clang::Expr *expr) { ConvertDeref(expr); }

void Converter::ConvertCast(clang::QualType qual_type, clang::QualType from,
                            int line) {
  log() << "[ConvertCast] Called from line " << line << '\n';
  // Rust only casts bools to integers.
  if (!from.isNull() && from->isBooleanType() && qual_type->isFloatingType()) {
    StrCat(keyword::kAs, "u8");
  }
  StrCat(keyword::kAs, GetUnsafeTypeAsString(qual_type));
}

Converter::TempMaterializationCtx
Converter::CollectRefBindingTempArgs(clang::CallExpr *expr) {
  TempMaterializationCtx ctx(expr->getNumArgs());
  for (unsigned i = 0; i < expr->getNumArgs(); ++i) {
    ctx.materialized_args[i] = GetRefBindingTempType(ctx_, expr, i);
  }
  return ctx;
}

std::string Converter::TempMaterializationCtx::Wrap(std::string str) const {
  if (temporary_bindings.empty()) {
    return str;
  }
  return std::format("{{ {} {} }}", temporary_bindings, str);
}

const std::string &Converter::TempMaterializationCtx::GetOrMaterialize(
    unsigned argument_num,
    llvm::function_ref<std::pair<std::string, std::string>(clang::QualType)>
        materialize_fn) {
  auto &str = materialized_refs_.at(argument_num);
  if (!str.empty()) {
    return str;
  }

  if (auto m = materialized_args.at(argument_num)) {
    auto [binding, ref] = materialize_fn(*m);
    temporary_bindings += std::move(binding);
    str = std::move(ref);
    return str;
  }

  static const std::string empty_str;
  return empty_str;
}

void Converter::PlaceholderCtx::dump() const {
  llvm::errs() << "is_receiver: " << is_receiver
               << ", is_cpp_ptr: " << is_cpp_ptr
               << ", maps_to_rust_ptr: " << maps_to_rust_ptr
               << ", declared_in_rule_as_rust_ptr: "
               << declared_in_rule_as_rust_ptr
               << ", access: " << static_cast<int>(access)
               << ", arg_idx: " << arg_idx
               << ", materialize_idx: " << materialize_idx << '\n';
}

std::string Converter::ConvertPlaceholder(clang::Expr *expr, clang::Expr *arg,
                                          const PlaceholderCtx &ph_ctx) {
  bool is_call = clang::isa<clang::CallExpr, clang::CXXConstructExpr>(expr);
  ScopedValue inline_args(
      inline_temporaries_,
      rule_temporaries_in_place_ && !ph_ctx.conditional &&
          (is_call ? !CallCanReturnArg(ctx_, expr, ph_ctx.arg_idx)
                   : inline_temporaries_));
  if (arg->getType()->isFunctionPointerType()) {
    return ConvertFnPtrPlaceholder(arg);
  }

  if (ph_ctx.declared_in_rule_as_rust_ptr && arg->getType()->isArrayType()) {
    return ConvertElementPtr(arg);
  }

  if (auto *init =
          RuleRegistry::BuildParamConversion(ctx_, expr, ph_ctx.arg_idx, arg)) {
    Buffer buf(*this);
    PushExprKind push(*this, ExprKind::RValue);
    ConvertInit(init->getType(), init);
    return std::move(buf).str();
  }

  if (auto *literal = clang::dyn_cast<clang::StringLiteral>(
          arg->IgnoreParens()->IgnoreImplicit());
      literal && arg->getType()->isArrayType() &&
      !IsCodeUnitStringLiteral(literal)) {
    MarkFresh();
    return GetCharArrayLiteral(literal);
  }

  if (ph_ctx.needs_materialization()) {
    auto materialized = ph_ctx.materialize_ctx->GetOrMaterialize(
        static_cast<unsigned>(ph_ctx.materialize_idx),
        [this, arg, &ph_ctx](clang::QualType type) {
          auto temporary = CreateTemporary(arg, type);
          if (rule_temporaries_in_place_ && !ph_ctx.conditional) {
            return std::pair(std::string(), temporary.Expression());
          }
          return std::pair(std::move(temporary.binding),
                           std::move(temporary.ref));
        });
    // The temporary is initialized in a statement, which ends its borrows.
    if (!materialized.empty()) {
      borrows_ = false;
      return materialized;
    }
  }

  // A pointer to the elements of the container is a new pointer, whatever the
  // rule does with it.
  if ((ph_ctx.needs_pointer_receiver() || ph_ctx.needs_ptr_wrap()) &&
      ParamIsElementPtr(expr, arg, ph_ctx.arg_idx)) {
    return ConvertElementPtr(arg);
  }

  if (ph_ctx.needs_pointer_receiver()) {
    // A reference marker is bound to the pointer, which it takes by value
    // and does not cast.
    bool binds = RuleRegistry::ParamBindsReference(ctx_, expr, ph_ctx.arg_idx);
    auto param_type = binds ? std::string()
                            : Mapper::GetParamType(*this, expr, ph_ctx.arg_idx);
    bool borrowed =
        !binds && (ph_ctx.access == TranslationRule::Access::kBorrow ||
                   ph_ctx.access == TranslationRule::Access::kBorrowMut);
    PushExprKind push(*this, borrowed ? ExprKind::Object : ExprKind::XValue);
    return ConvertPointerReceiver(arg, param_type, ph_ctx.implicit_convert_to);
  }

  // A container reached through a pointer, e.g., a reference, is indexed
  // through an explicit reference to it.
  ScopedValue autoref(
      autoref_mut_,
      ph_ctx.is_index_base
          ? std::optional(ph_ctx.access == TranslationRule::Access::kBorrowMut)
          : std::nullopt);

  if (ph_ctx.needs_object_receiver()) {
    Buffer buf(*this);
    PushExprKind push(*this, ExprKind::RValue);
    ConvertDeref(arg);
    return std::move(buf).str();
  }

  if (ph_ctx.needs_ptr_wrap()) {
    // A parameter object is initialized by a prvalue, and bound to.
    if (clang::isa<clang::MaterializeTemporaryExpr>(arg) ||
        (arg->isPRValue() &&
         RuleRegistry::ParamBindsReference(ctx_, expr, ph_ctx.arg_idx))) {
      return CreateTemporary(
                 arg, ctx_.getLValueReferenceType(
                          ph_ctx.implicit_convert_to.value_or(arg->getType())))
          .Expression();
    }
    // A reference parameter binds to an object of the same C++ type, whose
    // Rust type may differ, e.g., size_t and unsigned long.
    if (auto param_type = GetParamType(expr, ph_ctx.arg_idx);
        param_type && (*param_type)->isReferenceType() &&
        NeedsImplicitPointeeCast(*this, arg, *param_type)) {
      auto ptr = ConvertFreshObject(arg);
      PushExprKind push(*this, ExprKind::AddrOf);
      return ConvertPointeeCast(std::move(ptr), arg, *param_type);
    }
    return ConvertFreshObject(arg);
  }

  if (ph_ctx.needs_lvalue()) {
    return ConvertBorrowMut(arg);
  }

  // The rule takes the argument by value from an rvalue reference parameter,
  // e.g., push_back(T &&), and so C++ moves it.
  if (MovesRuleArg(expr, ph_ctx.arg_idx, arg, ph_ctx.access)) {
    auto *ref = clang::dyn_cast<clang::DeclRefExpr>(arg->IgnoreParenImpCasts());
    auto *var = ref ? clang::dyn_cast<clang::VarDecl>(ref->getDecl()) : nullptr;
    if (auto *record = arg->getType()->getAsCXXRecordDecl();
        record && (IsUserDefinedDecl(record) ||
                   (ph_ctx.access == TranslationRule::Access::kMove &&
                    GetBoundVar(var).init_arg))) {
      // A bound rvalue is no longer a temporary expression. Reuse its move
      // rule as well, rather than cloning the value through the binding.
      if (auto moved = ConvertMoveConstruction(arg)) {
        return *moved;
      }
      if (IsUserDefinedDecl(record)) {
        if (TypeIsCopyable(arg->getType())) {
          return ConvertRValue(arg);
        }
        return ConvertFreshRValue(arg);
      }
    }
  }

  // C++ constructs the object from a temporary too, e.g., push_back(T(1)),
  // which runs user code only for a user-defined type.
  if (auto *record = arg->getType()->getAsCXXRecordDecl();
      record && IsUserDefinedDecl(record) &&
      clang::isa<clang::MaterializeTemporaryExpr>(arg) &&
      (ph_ctx.access == TranslationRule::Access::kTake ||
       ph_ctx.access == TranslationRule::Access::kMove)) {
    if (auto moved = ConvertMoveConstruction(arg)) {
      return *moved;
    }
  }

  if (ph_ctx.access == TranslationRule::Access::kTake) {
    if (clang::isa<clang::MaterializeTemporaryExpr>(arg) ||
        arg->getType().isTriviallyCopyableType(ctx_)) {
      return ConvertFreshRValue(arg);
    }
    return ConvertTake(arg);
  }

  if (ph_ctx.access == TranslationRule::Access::kMove) {
    if (MovesFromArg(expr, ph_ctx.arg_idx, arg)) {
      auto ptr = ConvertPointer(arg);
      MarkFresh();
      return ConvertMoveThroughPointer(arg->getType(), ptr);
    }
    return ConvertFreshRValue(arg, ph_ctx.implicit_convert_to);
  }

  return ConvertRValue(arg, ph_ctx.implicit_convert_to);
}

std::optional<std::string>
Converter::ConvertMoveConstruction(clang::Expr *arg) {
  auto *record = arg->getType()->getAsCXXRecordDecl();
  if (!record) {
    return std::nullopt;
  }
  // C++ picks the move constructor, or else the copy constructor, whose const
  // reference binds the rvalue.
  const clang::CXXConstructorDecl *picked = nullptr;
  for (auto *ctor : record->ctors()) {
    if (ctor->isDeleted()) {
      continue;
    }
    if (ctor->isMoveConstructor()) {
      picked = ctor;
      break;
    }
    if (ctor->isCopyConstructor() && ctor->getParamDecl(0)
                                         ->getType()
                                         .getNonReferenceType()
                                         .isConstQualified()) {
      picked = ctor;
    }
  }
  if (!picked) {
    return std::nullopt;
  }
  auto *ctor = const_cast<clang::CXXConstructorDecl *>(picked);
  auto *init = MakeConstructExpr(ctx_, arg->getType(), ctor, arg);
  // Otherwise the construction is a bitwise move.
  if (!IsConvertibleCopyOrMoveConstructor(ctor) &&
      !Mapper::Contains(ctx_, init)) {
    return std::nullopt;
  }
  Buffer buf(*this);
  PushExprKind push(*this, ExprKind::FreshRValue);
  Convert(init);
  return std::move(buf).str();
}

std::string Converter::ConvertBorrowMut(clang::Expr *arg) {
  return ConvertLValue(arg);
}

std::string Converter::ConvertTake(clang::Expr *arg) {
  auto moved_from =
      IsImplicitReturnMove(arg) ? "" : GetMovedFromValue(arg->getType());
  auto lvalue = ConvertLValue(arg);
  MarkFresh();
  if (!moved_from.empty()) {
    return std::format("std::mem::replace(&mut {}, {})", std::move(lvalue),
                       std::move(moved_from));
  }
  return std::format("std::mem::take(&mut {})", std::move(lvalue));
}

bool Converter::IsImplicitReturnMove(clang::Expr *arg) const {
  auto *returned = return_value_ ? return_value_->IgnoreImplicit() : nullptr;
  auto *ctor = clang::dyn_cast_or_null<clang::CXXConstructExpr>(returned);
  if (!ctor || !ctor->getConstructor()->isMoveConstructor() ||
      ctor->getArg(0)->IgnoreParenImpCasts() != arg->IgnoreParenImpCasts()) {
    return false;
  }
  auto *ref = clang::dyn_cast<clang::DeclRefExpr>(arg->IgnoreParenImpCasts());
  auto *var = ref ? clang::dyn_cast<clang::VarDecl>(ref->getDecl()) : nullptr;
  return var && var->hasLocalStorage() && !var->getType()->isReferenceType();
}

std::string Converter::GetMovedFromValue(clang::QualType type) {
  if (!IsStdDecl(type->getAsCXXRecordDecl(), "basic_string")) {
    return {};
  }
  // A string is translated as a vector that ends with a null terminator, so an
  // empty vector is not a valid empty string.
  return Mapper::MapInitializer(*this, type);
}

std::string Converter::ConvertMoveThroughPointer(clang::QualType type,
                                                 const std::string &ptr) {
  if (auto moved_from = GetMovedFromValue(type); !moved_from.empty()) {
    return std::format("std::mem::replace(&mut *{}, {})", ptr, moved_from);
  }
  return std::format("cpp_move!({})", ptr);
}

std::string Converter::ConvertCopyThroughPointer(const std::string &ptr) {
  return std::format("unsafe {{ copy_constructed({}) }}", ptr);
}

std::string Converter::ConvertMappedMethodCall(
    clang::Expr *expr, const TranslationRule::MethodCallFragment &mc,
    llvm::ArrayRef<clang::TemplateArgument> bindings,
    llvm::ArrayRef<clang::Expr *> args, TempMaterializationCtx *ctx) {
  auto receiver = ConvertIRFragment(mc.receiver, bindings, expr, args, ctx);
  // A negation binds more loosely than the method call, e.g., (-1).abs().
  auto *ph = mc.receiver.size() == 1
                 ? std::get_if<TranslationRule::PlaceholderFragment>(
                       &mc.receiver.front())
                 : nullptr;
  auto *unary = ph ? clang::dyn_cast<clang::UnaryOperator>(
                         args[ph->n]->IgnoreParenNoopCasts(ctx_))
                   : nullptr;
  if (unary && (unary->getOpcode() == clang::UO_Minus ||
                unary->getOpcode() == clang::UO_Not)) {
    receiver = std::format("({})", receiver);
  }
  return receiver + ConvertIRFragment(mc.body, bindings, expr, args, ctx);
}

std::string Converter::GetMappedAsString(clang::Expr *expr, clang::Expr **args,
                                         unsigned num_args,
                                         TempMaterializationCtx *ctx) {
  auto [tgt_ir, bindings] = RuleRegistry::Search(ctx_, expr);
  if (!tgt_ir)
    return {};

  // The arguments that the rule would not evaluate once and in order are bound
  // to variables by a match. A value is bound by value, unless the rule takes a
  // pointer to it, and an object by a pointer to it. The temporaries that
  // objects are bound to live until the end of the statement, like those of
  // the C++ arguments.
  auto all_args = RuleRegistry::GetRuleArgs(ctx_, expr, args, num_args);

  // An argument that is the reference that another rule returns to its own
  // argument is that argument, after the rest of the other rule, unless the
  // rule may return a place, which can't be computed after something else.
  std::string effects;
  bool may_be_place = expr->isGLValue() && !isAddrOf() && !isVoid();
  for (size_t i = 0; !may_be_place && i < all_args.size(); ++i) {
    auto *returned = RuleRegistry::GetReturnedArg(ctx_, all_args[i]);
    if (!returned || returned->HasSideEffects(ctx_) ||
        llvm::any_of(all_args, [&](clang::Expr *arg) {
          return arg != all_args[i] && arg->HasSideEffects(ctx_);
        })) {
      continue;
    }
    PushExprKind push(*this, ExprKind::Void);
    effects += ToString(all_args[i]) + token::kSemiColon;
    all_args[i] = returned;
  }

  bool temporaries_in_place = !tgt_ir->usesInit() && tgt_ir->isFlatExpression();
  ScopedValue in_place(rule_temporaries_in_place_, temporaries_in_place);
  auto bind = tgt_ir->argsToBind(ctx_, expr, all_args, temporaries_in_place);
  auto *operand = tgt_ir->refExprOperand();
  auto effect = tgt_ir->refExprEffect();
  auto setup = tgt_ir->refExprSetup();
  // The C++ expression is a reference to the argument, or an element of it.
  auto *base = expr->isGLValue() ? tgt_ir->refExprBase() : nullptr;
  bool discards_ref = DiscardsRef(expr, *tgt_ir);

  // The temporaries of an argument that a pointer is returned to live as long
  // as the binding.
  if (base && !discards_ref && all_args[base->n]->HasSideEffects(ctx_) &&
      ReturnsPointerToArg(all_args[base->n])) {
    bind[base->n] = true;
  }
  // Construction happens inside the C++ call, after its fixed operands.
  // Plan fixed-operand bindings before checking for conflicting init borrows.
  auto num_params = std::min(tgt_ir->params.size(), all_args.size());
  bool always_constructs_init = tgt_ir->alwaysConstructsInit();
  auto init_bind = bind;
  if (always_constructs_init && HasReceiver(expr)) {
    for (size_t i = 0; i < num_params; ++i) {
      init_bind[i] = init_bind[i] || all_args[i]->HasSideEffects(ctx_);
    }
  }
  auto first = ArgsToEvaluateFirst(expr, *tgt_ir, all_args, init_bind);
  // The object that init constructs is constructed first, rather than its
  // arguments evaluated first one by one, and once if the body uses it more
  // than once.
  bool init_first =
      always_constructs_init &&
      (tgt_ir->initCopies() > 1 ||
       std::find(first.begin() + num_params, first.end(), true) != first.end());
  if (init_first) {
    bind = std::move(init_bind);
  } else if (init_bind != bind) {
    // A declined plan must not hide bindings needed by the original borrows.
    first = ArgsToEvaluateFirst(expr, *tgt_ir, all_args, bind);
  }
  std::vector<std::string> values, names;
  bool all_by_value = true;

  // Bindings in a global initializer are local to the expansion too.
  clang::DeclContext *binding_context = curr_function_;
  if (!binding_context) {
    auto unused_bind = bind;
    TranslationRule::AnyFragment(tgt_ir->body, [&](const auto &frag) {
      if (auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(&frag)) {
        unused_bind[ph->n] = false;
      }
      return false;
    });
    if (tgt_ir->usesInit() || llvm::is_contained(unused_bind, true)) {
      binding_context = clang::BlockDecl::Create(
          ctx_, ctx_.getTranslationUnitDecl(), expr->getExprLoc());
    }
  }

  for (size_t i = 0; binding_context && i < all_args.size(); ++i) {
    if ((!bind[i] && !first[i]) || (init_first && i >= num_params)) {
      continue;
    }

    // The rule takes the value of a transparent union.
    auto *arg = IgnoreTransparentUnion(all_args[i]);
    auto type = arg->getType();
    bool by_value = (arg->isPRValue() || first[i]) &&
                    !tgt_ir->takesAddress(ctx_, expr, i, arg);
    all_by_value &= by_value;
    if (!by_value && arg->isPRValue()) {
      arg = new (ctx_) clang::MaterializeTemporaryExpr(type, arg, false);
    }

    // A temporary is of the type of the parameter.
    std::optional<clang::QualType> convert_to;
    if (clang::isa<clang::MaterializeTemporaryExpr>(arg->IgnoreImpCasts())) {
      convert_to = GetParamImplicitConvertTarget(expr, i);
      type = convert_to.value_or(type);
    } else if (auto param = GetParamImplicitConvertTarget(expr, i);
               by_value && param && ctx_.hasSameUnqualifiedType(*param, type)) {
      // So is a value, whose Rust type may differ, e.g., size_t * and
      // unsigned long *.
      type = param->getUnqualifiedType();
    }

    auto var_type = by_value ? type : ctx_.getLValueReferenceType(type);
    auto loc = arg->getExprLoc();
    auto *var = clang::VarDecl::Create(
        ctx_, binding_context, loc, loc, &ctx_.Idents.get(NewTempName()),
        var_type, ctx_.getTrivialTypeSourceInfo(var_type, loc), clang::SC_None);
    bound_vars_[var] = {
        .by_value = by_value,
        .moved = first[i] && UsedOnce(*tgt_ir, i),
        .init_arg = tgt_ir->usesInit() && i >= tgt_ir->params.size(),
    };

    // The temporaries of a value, e.g., borrows, end with its block. The
    // value is of the type of the variable, which may differ in Rust from the
    // one of the translated argument, e.g., size_t and unsigned long for
    // std::move(x).
    if (by_value) {
      values.push_back(
          std::format("{{ {} }}", ConvertFreshRValue(arg, var_type)));
    } else {
      std::string ptr;
      {
        PushExprKind push(*this, ExprKind::Object);
        // The match owns the pointer, so a pointer variable is copied.
        ptr = MakeFresh(ConvertPointerReceiver(
            arg, ToString(ctx_.getPointerType(type)), convert_to));
      }
      if (NeedsImplicitPointeeCast(*this, arg, var_type)) {
        PushExprKind push(*this, ExprKind::AddrOf);
        ptr = ConvertPointeeCast(std::move(ptr), arg, var_type);
      }
      values.push_back(std::move(ptr));
    }

    names.push_back((by_value ? "mut " : "") + GetNamedDeclAsString(var));

    // Preserve the value category used to forward an init argument to its
    // constructor, in particular an rvalue that must be moved, not copied.
    all_args[i] = clang::DeclRefExpr::Create(ctx_, {}, {}, var, false, loc,
                                             type, clang::VK_LValue);
    if (i >= tgt_ir->params.size() && arg->isXValue()) {
      all_args[i] = clang::ImplicitCastExpr::Create(
          ctx_, type, clang::CK_NoOp, all_args[i], nullptr, clang::VK_XValue,
          clang::FPOptionsOverride());
    }
    if (by_value && !type->isRecordType()) {
      all_args[i] = clang::ImplicitCastExpr::Create(
          ctx_, type, clang::CK_LValueToRValue, all_args[i], nullptr,
          clang::VK_PRValue, clang::FPOptionsOverride());
    }

    // The variable is passed instead of a temporary.
    if (ctx && i >= HasReceiver(expr)) {
      ctx->materialized_args[i - HasReceiver(expr)].reset();
    }
  }

  if (init_first) {
    values.push_back(
        std::format("{{ {} }}", ConvertInitFragment(expr, all_args)));
    auto name = NewTempName();
    names.push_back("mut " + name);
    bound_inits_.emplace(expr, std::move(name));
  }

  auto saved_borrows = std::exchange(mut_borrows_, {});
  auto saved_borrowed_args = std::exchange(borrowed_args_, {});
  auto outer_borrows = std::exchange(borrows_, false);
  BorrowArgsForCall(expr, *tgt_ir, all_args);

  bool place = false;
  // The statements of the rule are in the block that binds the values, if
  // they are bound by lets.
  bool let_block = !values.empty() && all_by_value && mut_borrows_.empty();
  std::string result;
  if (discards_ref) {
    // The reference to the argument is not used.
    result = ConvertIRFragment(effect, bindings, expr, all_args, ctx);
    if (!let_block) {
      result = '{' + result + '}';
    }
  } else if (base && ReturnsPointerToArg(all_args[base->n])) {
    auto str = ConvertIRFragment(effect, bindings, expr, all_args, ctx) +
               ConvertIRFragment(setup, bindings, expr, all_args, ctx);

    std::string index;
    if (operand->size() > 1) {
      index = ConvertIRFragment(llvm::ArrayRef(*operand).drop_front(), bindings,
                                expr, all_args, ctx);
      index = index.substr(1, index.size() - 2);
    }

    result = str + ConvertPointerToArg(all_args[base->n], index);
    if (!str.empty() && !let_block) {
      result = '{' + result + '}';
    }
  } else if (base && isAddrOf()) {
    // A pointer to the place is a raw one.
    auto &prefix = std::get<std::unique_ptr<TranslationRule::RefExprFragment>>(
                       tgt_ir->body.back())
                       ->prefix;
    result = std::format(
        "{}{}{} {}", ConvertIRFragment(effect, bindings, expr, all_args, ctx),
        ConvertIRFragment(setup, bindings, expr, all_args, ctx),
        prefix == "&mut" ? "&raw mut"
        : prefix == "&"  ? "&raw const"
                         : prefix,
        ConvertIRFragment(*operand, bindings, expr, all_args, ctx));
    if (!effect.empty() || !setup.empty()) {
      result = '{' + result + '}';
    }
  } else {
    place = operand && !isAddrOf() && !isVoid();
    result = ConvertIRFragment(place && values.empty() && effect.empty() &&
                                       setup.empty()
                                   ? *operand
                                   : tgt_ir->body,
                               bindings, expr, all_args, ctx);
    if (tgt_ir->multi_statement &&
        (!let_block || place || tgt_ir->returnsMarker(expr))) {
      result = '{' + result + '}';
    }
    if (tgt_ir->returnsMarker(expr)) {
      result = GetReferredObjectPointer(
          std::format("({})", result),
          ctx_.getLValueReferenceType(expr->getType()));
    }
  }

  // The arguments borrowed through pointers are borrowed for the whole call.
  // The borrows made while converting the rule wrap its statements too, which
  // weren't put in a block if they were to be in the block of the lets.
  if (let_block && !mut_borrows_.empty()) {
    result = '{' + result + '}';
  }
  for (auto &[place, name] : std::ranges::reverse_view(mut_borrows_)) {
    result = std::format("{}.with_mut(|{}| {})", place, name, result);
  }
  mut_borrows_ = std::move(saved_borrows);
  borrowed_args_ = std::move(saved_borrowed_args);

  // A pointer that the rule returns doesn't need the borrows of its arguments,
  // e.g., of the map that std::map::operator[] inserts into, which end with
  // the block, unless it may point to a temporary, which would end too.
  if (borrows_ && tgt_ir->returnsPointer(expr) &&
      llvm::none_of(all_args,
                    [&](clang::Expr *arg) { return CreatesTemporary(arg); })) {
    result = std::format("({{ {} }})", result);
    borrows_ = false;
  }
  borrows_ |= outer_borrows;

  // The values, whose temporaries end with them, are bound by lets, unless
  // the call is a place in one of them. Pointers to objects are bound by a
  // match, which keeps their temporaries until the end of the statement.
  if (!values.empty() && all_by_value && !place) {
    std::string lets;
    for (size_t i = 0; i < values.size(); ++i) {
      lets += std::format("let {} = {};", names[i], values[i]);
    }
    result = std::format("{{ {} {} }}", lets, result);
  } else if (!values.empty()) {
    result =
        std::format("match ({},) {{ ({},) => {{ {} }} }}",
                    llvm::join(values, ", "), llvm::join(names, ", "), result);
  }

  // A place is reached through a reference to it, out of the match or the
  // block that computes it, so that it can be assigned.
  if (place) {
    result = !values.empty() || !effect.empty() || !setup.empty()
                 ? std::format("(*{})", result)
                 : std::format("({})", result);
    if (auto wrap = std::exchange(autoref_mut_, std::nullopt)) {
      result = std::format("({} {})", *wrap ? "&mut" : "&", result);
    }
  }

  returned_place_ = place && base;
  bound_inits_.erase(expr);

  if (!effects.empty()) {
    result = std::format("{{ {} {} }}", effects, result);
  }
  if (auto referred = RuleRegistry::GetReferenceReturnedByReference(expr);
      !referred.isNull() && IsReferenceToObject(referred) &&
      tgt_ir->returnsPointer(expr)) {
    result = CollapseReference(result, referred, place);
  }
  return result;
}

std::string Converter::CollapseReference(std::string_view result,
                                         clang::QualType referred,
                                         bool is_place) {
  auto type = ToString(ctx_.getPointerType(referred->getPointeeType()));
  if (is_place) {
    return std::format("(*(({}).as_ptr() as {}))", result, type);
  }
  return std::format("((*({})).as_ptr() as {})", result, type);
}

bool Converter::UsedOnce(const TranslationRule::ExprRule &rule, unsigned n) {
  unsigned uses = 0;
  TranslationRule::AnyFragment(rule.body, [&](const auto &frag) {
    auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(&frag);
    if (ph && ph->n == n) {
      uses += ph->conditional ? 2 : 1;
    }
    return false;
  });
  return uses == 1;
}

namespace {
// The variables that expr names, other than pointers and references, whose
// targets Rust doesn't borrow through the names.
void CollectNamedObjects(const clang::Stmt *stmt,
                         std::vector<const clang::VarDecl *> &vars) {
  if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(stmt)) {
    auto *var = clang::dyn_cast<clang::VarDecl>(ref->getDecl());
    if (var && !var->getType()->isPointerType() &&
        !var->getType()->isReferenceType()) {
      vars.push_back(var);
    }
  }
  for (auto *child : stmt->children()) {
    if (child) {
      CollectNamedObjects(child, vars);
    }
  }
}
} // namespace

// The object that init constructs from the remaining arguments, unless it may
// not be constructed, is constructed first if any of them names an object that
// the body borrows mutably, which Rust doesn't let the construction borrow too.
std::vector<bool> Converter::ArgsToEvaluateFirst(
    clang::Expr *, const TranslationRule::ExprRule &rule,
    llvm::ArrayRef<clang::Expr *> args, const std::vector<bool> &) {
  std::vector<bool> first(args.size());
  if (!rule.alwaysConstructsInit()) {
    return first;
  }
  auto num_params = std::min(rule.params.size(), args.size());
  std::vector<const clang::VarDecl *> borrowed;
  TranslationRule::AnyFragment(rule.body, [&](const auto &frag) {
    auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(&frag);
    if (ph && ph->n < num_params &&
        ph->access == TranslationRule::Access::kBorrowMut) {
      CollectNamedObjects(args[ph->n], borrowed);
    }
    return false;
  });
  if (llvm::any_of(args.drop_front(num_params), [&](clang::Expr *arg) {
        return llvm::any_of(borrowed, [&](const clang::VarDecl *var) {
          return ReferencesVar(arg, var);
        });
      })) {
    std::fill(first.begin() + num_params, first.end(), true);
  }
  return first;
}

std::string Converter::GetCvObjectAsString(clang::QualType object) {
  auto spelling = GetUnboxedTypeAsString(object.getUnqualifiedType());
  if (object.isVolatileQualified()) {
    spelling = std::format("Volatile<{}>", spelling);
  }
  if (object.isConstQualified()) {
    spelling = std::format("Const<{}>", spelling);
  }
  return spelling;
}

std::string Converter::GetReferenceMarkerAsString(clang::QualType type) {
  return std::format("{}<{}>",
                     GetReferenceMarker(type->isRValueReferenceType()),
                     GetCvObjectAsString(type->getPointeeType()));
}

std::string Converter::GetPointerMarkerAsString(clang::QualType type) {
  return std::format("{}<{}>", GetPointerMarker(),
                     GetCvObjectAsString(type->getPointeeType()));
}

const char *Converter::GetReferenceMarker(bool is_rvalue) const {
  return is_rvalue ? "RvalueRef" : "LvalueRef";
}

const char *Converter::GetParameterObjectMarker() const {
  return "ParameterObject";
}

const char *Converter::GetPointerMarker() const { return "Pointer"; }

std::string Converter::GetParameterObjectType(clang::QualType type) {
  return std::format("{}<{}>", GetParameterObjectMarker(),
                     GetUnboxedTypeAsString(type.getUnqualifiedType()));
}

void Converter::EmitConstructorAttrs(const clang::CXXRecordDecl *decl) {
  if (!ImplementsConstructor(ctx_.getCanonicalTagType(decl))) {
    return;
  }
  std::vector<clang::CXXConstructorDecl *> ctors;
  for (auto *ctor : decl->ctors()) {
    ctors.push_back(ctor);
  }
  for (auto *ctor :
       GetTemplateInstantiatedCtors(const_cast<clang::CXXRecordDecl *>(decl))) {
    ctors.push_back(ctor);
  }
  auto record = GetRecordName(decl);
  std::unordered_set<std::string> arg_types;
  std::string attrs;
  for (auto *ctor : ctors) {
    auto method = GetInitMethod(ctor);
    if (!method || !IsEmittedConstructor(ctor)) {
      continue;
    }
    if (!llvm::all_of(ctor->parameters(), [](auto *param) {
          auto type = param->getType();
          return ImplementsConstructor(type) &&
                 !type.getNonReferenceType().isVolatileQualified();
        })) {
      continue;
    }
    std::vector<std::string> params{*method};
    for (auto *param : ctor->parameters()) {
      params.push_back(GetConstructorArgType(param));
    }
    [[maybe_unused]] bool is_unique =
        arg_types.insert(llvm::join(llvm::drop_begin(params), ",")).second;
    assert(is_unique && "two constructors take the same Rust arguments");
    if (auto *trait = GetRecordTrait(ctor)) {
      converted_record_traits_.emplace(record, trait->name);
    }
    attrs += std::format("#[constructor({})]", llvm::join(params, ", "));
  }
  if (!attrs.empty()) {
    StrCat("#[derive(Constructors)]", attrs);
  }
}

std::string Converter::GetConstructorArgType(const clang::ParmVarDecl *param) {
  ScopedValue in_formals(in_function_formals_, true);
  auto type = param->getType();
  if (UsesReturnSlot(type)) {
    return GetParameterObjectType(type);
  }
  if (IsReferenceToObject(type)) {
    return GetReferenceMarkerAsString(type);
  }
  if (UsesPointerMarker(type)) {
    return GetPointerMarkerAsString(type);
  }
  return GetParamTypeAsString(param);
}

std::string Converter::GetParamTypeAsString(const clang::ParmVarDecl *param) {
  return ToString(GetConvertedVarType(param));
}

bool Converter::ReturnsPointerToArg(clang::Expr *) { return false; }

std::string Converter::ConvertPointerToArg(clang::Expr *, std::string_view) {
  llvm_unreachable("the reference to the argument is a place");
}

std::string Converter::ConvertIRFragment(
    llvm::ArrayRef<TranslationRule::BodyFragment> fragments,
    llvm::ArrayRef<clang::TemplateArgument> bindings, clang::Expr *expr,
    llvm::ArrayRef<clang::Expr *> all_args, TempMaterializationCtx *ctx) {
  using namespace TranslationRule;

  std::string result;
  for (auto &frag : fragments) {
    if (auto *t = std::get_if<TextFragment>(&frag)) {
      result += t->text;
    } else if (auto *g = std::get_if<GenericFragment>(&frag)) {
      if (g->n <= bindings.size()) {
        result += GetTemplateArgumentAsString(bindings[g->n - 1]);
      } else {
        assert(expr && "unbound generic outside an expression rule");
        result += GetTemplateArgumentAsString(clang::TemplateArgument(
            RuleRegistry::GetGenericType(ctx_, expr, g->n)));
      }
    } else if (auto *ph = std::get_if<PlaceholderFragment>(&frag)) {
      assert(expr && "placeholder outside an expression rule");
      auto arg_idx = ph->n;
      assert(arg_idx < all_args.size());
      auto *arg = all_args[arg_idx];
      // The argument is borrowed for the whole call.
      if (auto it = borrowed_args_.find(arg); it != borrowed_args_.end()) {
        result += std::format("(*{})", it->second);
        MarkNotFresh();
        continue;
      }
      bool is_receiver = HasReceiver(expr) && arg_idx == 0;
      bool cpp_ptr = arg->getType()->isPointerType();
      bool is_cpp_ptr =
          cpp_ptr && RuleRegistry::ParamTakesPointerValue(expr, arg_idx);

      PlaceholderCtx ph_ctx{
          .arg_idx = arg_idx,
          .implicit_convert_to = GetParamImplicitConvertTarget(expr, arg_idx),
          .materialize_ctx = ctx,
          .conditional = ph->conditional,
          .materialize_idx =
              is_receiver ? -1 : ((int)arg_idx - HasReceiver(expr)),
          .access = ph->access,
          .is_receiver = is_receiver,
          .is_cpp_ptr = is_cpp_ptr,
          // Whatever its spelling, a pointer in C++ is converted as one.
          .maps_to_rust_ptr =
              !cpp_ptr && RuleRegistry::MapsToPointer(
                              ctx_, arg->IgnoreParenNoopCasts(ctx_)->getType()),
          .declared_in_rule_as_rust_ptr =
              RuleRegistry::ParamIsPointer(ctx_, expr, arg_idx),
          .is_index_base = ph->is_index_base,
      };
      // A value is read in a block, which ends its borrows before the rule
      // accesses what they borrow, unless it may point to a temporary, which
      // would end too.
      auto outer_borrows = std::exchange(borrows_, false);
      auto value = ConvertPlaceholder(expr, arg, ph_ctx);
      if (borrows_ && isFresh() && !CreatesTemporary(arg)) {
        value = std::format("({{ {} }})", value);
        borrows_ = false;
      } else if (IsStructLiteral(arg)) {
        value = std::format("({})", value);
      }
      borrows_ |= outer_borrows;
      if (auto marker =
              RuleRegistry::GetParamReferenceMarker(ctx_, expr, arg_idx)) {
        value = std::format("({}).{}()", value,
                            TranslationRule::GetBindMethod(*marker));
      }
      result += value;
    } else if (std::get_if<TranslationRule::VaArgsFragment>(&frag)) {
      assert(expr && "variadic arguments outside an expression rule");
      result += ConvertVariadicTail(expr, all_args);
    } else if (std::get_if<TranslationRule::RetFragment>(&frag)) {
      assert(expr && in_place_.expr == expr &&
             "ret outside the storage of the result");
      result += std::format("({})", in_place_.receiver);
    } else if (std::get_if<TranslationRule::InitFragment>(&frag)) {
      assert(expr && "init outside an expression rule");
      result += ConvertInitFragment(expr, all_args);
    } else if (auto *mc =
                   std::get_if<std::unique_ptr<MethodCallFragment>>(&frag)) {
      result += ConvertMappedMethodCall(expr, **mc, bindings, all_args, ctx);
    } else if (auto *re =
                   std::get_if<std::unique_ptr<RefExprFragment>>(&frag)) {
      result += ConvertIRFragment((*re)->setup, bindings, expr, all_args, ctx) +
                (*re)->prefix + ' ' +
                ConvertIRFragment((*re)->inner, bindings, expr, all_args, ctx);
    } else if (auto *call =
                   std::get_if<std::unique_ptr<GenericCallFragment>>(&frag)) {
      result += ConvertGenericCall(**call, bindings, expr, all_args, ctx);
    }
  }

  return result;
}

std::string Converter::ConvertGenericCall(
    const TranslationRule::GenericCallFragment &call,
    llvm::ArrayRef<clang::TemplateArgument> bindings, clang::Expr *expr,
    llvm::ArrayRef<clang::Expr *> args, TempMaterializationCtx *ctx) {
  std::vector<std::string> call_args;
  for (const auto &arg : call.args) {
    call_args.push_back(ConvertIRFragment(arg, bindings, expr, args, ctx));
  }
  clang::QualType type;
  if (call.generic <= bindings.size() &&
      bindings[call.generic - 1].getKind() == clang::TemplateArgument::Type) {
    type = bindings[call.generic - 1].getAsType();
  } else {
    assert(expr && "unbound generic outside an expression rule");
    type = RuleRegistry::GetGenericType(ctx_, expr, call.generic);
  }
  if (call.method == "default_constructed") {
    assert(call_args.empty() && "default_constructed takes no arguments");
    auto *cxx = type->getAsCXXRecordDecl();
    if (!cxx || cxx->isUnion() || !IsUserDefinedDecl(cxx) ||
        cxx->hasTrivialDefaultConstructor()) {
      return GetUnboxedDefaultAsString(type);
    }
  }

  return std::format("<{}{}>::{}({})", GetUnboxedTypeAsString(type),
                     GetRequirementTrait(call, expr), call.method,
                     llvm::join(call_args, ", "));
}

std::string
Converter::GetRequirementTrait(const TranslationRule::GenericCallFragment &call,
                               const clang::Expr *expr) {
  const auto *rule = expr ? RuleRegistry::GetExprRule(ctx_, expr) : nullptr;
  if (!rule || call.generic > rule->generics.size()) {
    return {};
  }
  for (const auto &bound : rule->generics[call.generic - 1]) {
    auto *requirement = RuleRegistry::GetRequirement(ctx_, bound.trait_name);
    if (!requirement ||
        requirement->lookup(&ctx_.Idents.get(call.method)).empty()) {
      continue;
    }
    if (bound.types.empty()) {
      return " as " + bound.trait_name;
    }
    std::vector<std::string> inferred(bound.types.size(), "_");
    return std::format(" as {}<{}>", bound.trait_name,
                       llvm::join(inferred, ", "));
  }
  return {};
}

std::string Converter::DerefPtrExpr(std::string_view ptr_expr,
                                    clang::QualType pointee_type) {
  return std::format("({}{})", GetPointerDerefPrefix(pointee_type), ptr_expr);
}

std::string Converter::AssignPtrExpr(
    std::string_view ptr, clang::QualType type,
    llvm::function_ref<std::string(std::string_view)> value) {
  return std::format("{}.write({})", ptr, value(DerefPtrExpr(ptr, type)));
}

std::string
Converter::ConvertVariadicTail(clang::Expr *expr,
                               llvm::ArrayRef<clang::Expr *> all_args) {
  const auto *tgt_ir = RuleRegistry::GetExprRule(ctx_, expr);
  unsigned fixed = tgt_ir ? tgt_ir->params.size() : 0;

  Buffer buf(*this);
  StrCat("Box::<[VaArg]>::from([");
  EmitVariadicArgs(all_args.drop_front(fixed),
                   /*into_va_arg=*/true);
  StrCat("])");
  return std::move(buf).str();
}

std::string
Converter::ConvertInitFragment(clang::Expr *expr,
                               llvm::ArrayRef<clang::Expr *> all_args) {
  const auto *tgt_ir = RuleRegistry::GetExprRule(ctx_, expr);
  if (!tgt_ir || !tgt_ir->usesInit()) {
    llvm::report_fatal_error("expression rule does not use Init");
  }
  if (auto it = bound_inits_.find(expr); it != bound_inits_.end()) {
    return it->second;
  }
  auto type = RuleRegistry::GetInitType(ctx_, expr);

  Buffer buf(*this);
  PushExprKind push(*this, ExprKind::RValue);
  auto *init = ConvertConstructFromArgs(
      type, all_args.drop_front(tgt_ir->params.size()), expr->getExprLoc());
  auto value = std::move(buf).str();
  return IsStructLiteral(init) ? std::format("({})", value) : value;
}

clang::Expr *
Converter::ConvertConstructFromArgs(clang::QualType type,
                                    llvm::ArrayRef<clang::Expr *> args,
                                    clang::SourceLocation loc) {
  auto *init = BuildInitExpr(GetSema(), type, args, loc);
  assert(init && "type cannot be initialized from the arguments");
  if (args.empty() &&
      !clang::isa<clang::CXXConstructExpr>(init->IgnoreImplicit())) {
    StrCat(GetDefaultAsString(type));
    return init;
  }
  ConvertInit(type, init);
  return init;
}

void Converter::ConvertInit(clang::QualType type, clang::Expr *init) {
  if (auto *ctor =
          clang::dyn_cast<clang::CXXConstructExpr>(init->IgnoreImplicit())) {
    ConvertConstructedValue(type, ctor);
    return;
  }
  Convert(init, type);
}

std::string Converter::AccessLValueObject(clang::MemberExpr *member) {
  auto *object = member->getBase();
  auto type = object->getType();
  if (type->isPointerType() ||
      (IsReferenceType(object) && clang::isa<clang::CallExpr>(object))) {
    return std::format("({}{})", GetPointerDerefPrefix(type->getPointeeType()),
                       ToString(object));
  }
  return ToString(object);
}

bool Converter::isLValue() const {
  return curr_expr_kind_.empty() || curr_expr_kind_.back() == ExprKind::LValue;
}

bool Converter::isRValue() const {
  return curr_expr_kind_.empty() ||
         curr_expr_kind_.back() == ExprKind::RValue || isFreshRValue();
}

bool Converter::isFreshRValue() const {
  return !curr_expr_kind_.empty() &&
         curr_expr_kind_.back() == ExprKind::FreshRValue;
}

bool Converter::isXValue() const {
  return !curr_expr_kind_.empty() && curr_expr_kind_.back() == ExprKind::XValue;
}

bool Converter::isAddrOf() const {
  return !curr_expr_kind_.empty() &&
         (curr_expr_kind_.back() == ExprKind::AddrOf ||
          curr_expr_kind_.back() == ExprKind::Object);
}

bool Converter::isObject() const {
  return !curr_expr_kind_.empty() && curr_expr_kind_.back() == ExprKind::Object;
}

bool Converter::DiscardsRef(const clang::Expr *expr,
                            const TranslationRule::ExprRule &rule) const {
  return expr->isGLValue() && isVoid() && rule.refExprDiscardable();
}

bool Converter::isVoid() const {
  return curr_expr_kind_.empty() || curr_expr_kind_.back() == ExprKind::Void;
}

bool Converter::isCallee() const {
  return !curr_expr_kind_.empty() && curr_expr_kind_.back() == ExprKind::Callee;
}

bool Converter::ShouldReplaceWithMappedBody(
    const clang::ValueDecl *decl) const {
  return !clang::isa<clang::FunctionDecl>(decl) || !isAddrOf();
}

void Converter::EmitFresh(std::string_view str) {
  StrCat(str);
  MarkFresh();
}

void Converter::SetValueFreshness(clang::QualType type) {
  if (TypeIsCopyable(type)) {
    MarkRead();
  } else {
    MarkNotFresh();
  }
}

Converter::PushExprKind::PushExprKind(Converter &c, ExprKind k, bool enabled,
                                      const char *file, int line)
    : c(c), pushed(enabled) {
  if (pushed) {
    c.curr_expr_kind_.push_back(k);
  }

  // In the order of ExprKind.
  static constexpr const char *kNames[] = {
      "Callee", "LValue", "RValue", "FreshRValue",
      "XValue", "AddrOf", "Object", "Void",
  };
  log() << "PushExprKind " << file << ':' << line << " [";
  for (auto kind : c.curr_expr_kind_) {
    log() << kNames[static_cast<unsigned>(kind)] << ", ";
  }
  log() << "]\n";
}

void Converter::ConvertConstructedValue(clang::QualType type,
                                        clang::CXXConstructExpr *ctor) {
  ConvertVarInit(type, ctor);
}

const char *Converter::GetPointerDerefPrefix(clang::QualType pointee_type) {
  return token::kStar;
}

} // namespace cpp2rust

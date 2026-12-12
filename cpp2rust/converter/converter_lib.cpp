// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/converter_lib.h"

#include <clang/AST/DeclFriend.h>
#include <clang/AST/DeclTemplate.h>
#include <clang/AST/ExprCXX.h>
#include <clang/AST/ExprConcepts.h>
#include <clang/AST/Mangle.h>
#include <clang/AST/ParentMapContext.h>
#include <clang/AST/StmtVisitor.h>
#include <clang/Basic/SourceManager.h>
#include <clang/Basic/Version.h>
#include <clang/Lex/Lexer.h>
#include <clang/Sema/Initialization.h>
#include <clang/Sema/Lookup.h>
#include <clang/Sema/Sema.h>
#include <llvm/Support/ConvertUTF.h>
#include <llvm/Support/ErrorHandling.h>
#include <llvm/Support/raw_ostream.h>

#include <algorithm>
#include <array>
#include <cctype>
#include <filesystem>
#include <format>
#include <ranges>
#include <unordered_set>

#include "converter/converter.h"
#include "converter/lex.h"
#include "converter/mapper.h"
#include "converter/rules/decls.h"
#include "converter/rules/registry.h"

// https://doc.rust-lang.org/reference/keywords.html
static const char rust_keywords[][12] = {
    // Strict keywords
    "as",
    "async",
    "await",
    "crate",
    "dyn",
    "fn",
    "impl",
    "in",
    "let",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "pub",
    "ref",
    "self",
    "Self",
    "super",
    "trait",
    "type",
    "unsafe",
    "use",
    "where",
    // Reserved keywords
    "abstract",
    "become",
    "box",
    "final",
    "gen",
    "macro",
    "override",
    "priv",
    "unsized",
    "yield",
    // Weak keywords
    "macro_rules",
    "raw",
    "safe",
    // Standard library keywords
    "vec",
    "Err",
};

namespace cpp2rust {

bool IsGlobalVar(const clang::VarDecl *decl) {
  return decl->isFileVarDecl() || decl->isStaticLocal() ||
         decl->isLocalExternDecl();
}

bool IsGlobalVar(const clang::Expr *expr) {
  expr = expr->IgnoreImplicit();
  const auto *decl_ref = clang::dyn_cast<clang::DeclRefExpr>(expr);
  if (!decl_ref) {
    return false;
  }

  if (auto *decl = clang::dyn_cast<clang::VarDecl>(decl_ref->getDecl())) {
    return IsGlobalVar(decl);
  }
  return false;
}

const clang::ValueDecl *GetBuiltinDecl(const clang::Expr *expr) {
  const auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(expr);
  if (!cast || cast->getCastKind() != clang::CK_BuiltinFnToFnPtr) {
    return nullptr;
  }
  const auto *decl_ref =
      clang::dyn_cast<clang::DeclRefExpr>(cast->getSubExpr());
  return decl_ref ? decl_ref->getDecl()->getAsFunction() : nullptr;
}

bool IsBuiltinConstantP(const clang::Expr *expr) {
  if (const auto *value_decl = GetBuiltinDecl(expr); value_decl) {
    return value_decl->getName() == "__builtin_constant_p";
  }
  return false;
}

bool IsRustConstEvaluableExpr(const clang::Expr *expr) {
  expr = expr->IgnoreParenImpCasts();
  if (clang::isa<clang::IntegerLiteral, clang::ConceptSpecializationExpr>(
          expr)) {
    return true;
  }
  if (auto *trait = clang::dyn_cast<clang::UnaryExprOrTypeTraitExpr>(expr)) {
    return trait->getKind() == clang::UnaryExprOrTypeTrait::UETT_SizeOf;
  }
  if (auto *unary = clang::dyn_cast<clang::UnaryOperator>(expr)) {
    return unary->getOpcode() == clang::UO_LNot &&
           IsRustConstEvaluableExpr(unary->getSubExpr());
  }
  if (auto *binary = clang::dyn_cast<clang::BinaryOperator>(expr)) {
    return (binary->isEqualityOp() || binary->isRelationalOp()) &&
           IsRustConstEvaluableExpr(binary->getLHS()) &&
           IsRustConstEvaluableExpr(binary->getRHS());
  }
  return false;
}

std::string GetEscapedCharLiteral(char character) {
  switch (character) {
  case '"':
    return "\\\"";
  case '\'':
    return "\\'";
  case '\\':
    return "\\\\";
  case '\n':
    return "\\n";
  case '\r':
    return "\\r";
  case '\t':
    return "\\t";
  case '\0':
    return "\\0";
  }
  auto uc = static_cast<unsigned char>(character);
  if (uc < 0x20 || uc >= 0x7F) {
    return std::format("\\x{:02x}", uc);
  }
  return std::string(1, character);
}

std::string GetAssertMessageAsString(const clang::Expr *expr,
                                     const clang::ASTContext &ctx) {
  auto text = clang::Lexer::getSourceText(
      clang::CharSourceRange::getTokenRange(expr->getSourceRange()),
      ctx.getSourceManager(), ctx.getLangOpts());
  auto start = reinterpret_cast<const llvm::UTF8 *>(text.data());
  bool utf8 = llvm::isLegalUTF8String(&start, start + text.size());
  std::string message = R"(, ")";
  for (char c : text) {
    // Doubled so that assert! does not read them as a format placeholder.
    if (c == '{' || c == '}') {
      message += c;
    }
    // A str holds UTF-8, but the message need not be exact.
    if (static_cast<unsigned char>(c) >= 0x80) {
      message += utf8 ? std::string(1, c) : "\\u{fffd}";
    } else {
      message += GetEscapedCharLiteral(c);
    }
  }
  return message + '"';
}

bool IsComparisonWithNullOp(const clang::BinaryOperator *expr) {
  if (!expr->isComparisonOp()) {
    return false;
  }
  auto rhs = expr->getRHS()->IgnoreParenCasts();
  // C++ nullptr/NULL
  if (clang::isa<clang::CXXNullPtrLiteralExpr>(rhs) ||
      clang::isa<clang::GNUNullExpr>(rhs)) {
    return true;
  }
  // C NULL
  if (auto lit = clang::dyn_cast<clang::IntegerLiteral>(rhs)) {
    return lit->getValue() == 0 &&
           expr->getLHS()->IgnoreParenImpCasts()->getType()->isPointerType();
  }
  return false;
}

bool IsInMainFile(const clang::Decl *decl) {
  const auto &ctx = decl->getASTContext();
  const auto &src_mgr = ctx.getSourceManager();
  const auto loc = decl->getBeginLoc();
  return src_mgr.isInMainFile(src_mgr.getExpansionLoc(loc));
}

bool IsUnionArrayMember(const clang::Expr *base) {
  if (auto *me =
          clang::dyn_cast<clang::MemberExpr>(base->IgnoreParenImpCasts())) {
    if (auto *fd = clang::dyn_cast<clang::FieldDecl>(me->getMemberDecl())) {
      return fd->getParent()->isUnion() && fd->getType()->isArrayType();
    }
  }
  return false;
}

clang::Expr *SubscriptedArray(clang::Expr *base) {
  while (auto *sub = clang::dyn_cast<clang::ArraySubscriptExpr>(
             base->IgnoreImplicit())) {
    base = sub->getBase();
  }
  return base;
}

// TODO: this will be gone when the AST matcher lands
bool IsStringLiteralExpr(const clang::Expr *expr) {
  const auto *stripped = expr->IgnoreParens()->IgnoreImplicit();
  return clang::isa<clang::StringLiteral>(stripped) ||
         clang::isa<clang::PredefinedExpr>(stripped);
}

bool IsCodeUnitStringLiteral(const clang::StringLiteral *expr) {
  return expr->getCharByteWidth() != 1 ||
         expr->getType()->getArrayElementTypeNoTypeQual()->isChar8Type();
}

std::string GetNumAsString(llvm::APFloat value) {
  auto format = [&](std::string_view ty, std::string finite) {
    if (value.isNaN()) {
      if (value.isNegative()) {
        return std::format("(-{}::NAN)", ty);
      }
      return std::format("{}::NAN", ty);
    }
    if (value.isInfinity()) {
      return std::format("{}::{}INFINITY", ty,
                         value.isNegative() ? "NEG_" : "");
    }
    return finite;
  };
  switch (llvm::APFloat::SemanticsToEnum(value.getSemantics())) {
  case llvm::APFloat::S_IEEEsingle:
    return format("f32", std::format("{}_f32", value.convertToFloat()));
  case llvm::APFloat::S_x87DoubleExtended: {
    bool loses_info = false;
    value.convert(llvm::APFloat::IEEEdouble(),
                  llvm::APFloat::rmNearestTiesToEven, &loses_info);
  }
    [[fallthrough]];
  case llvm::APFloat::S_IEEEdouble:
    return format("f64", std::format("{}_f64", value.convertToDouble()));
  default:
    assert(false && "unsupported floating-point semantics");
    return {};
  }
}

static bool IsAnonymousUnionObject(const clang::Decl *decl) {
  auto *var = clang::dyn_cast<clang::VarDecl>(decl);
  if (!var) {
    return false;
  }
  auto *record = var->getType()->getAsRecordDecl();
  return record && record->isAnonymousStructOrUnion();
}

bool IsUserDefinedDecl(const clang::Decl *decl) {
  const auto &ctx = decl->getASTContext();
  const auto &src_mgr = ctx.getSourceManager();
  // Look at the definition, if any; otherwise, a declaration in a system
  // header makes the entity a library one.
  auto use_definition = [&](auto *redeclarable, const clang::Decl *definition) {
    if (definition) {
      decl = definition;
      return true;
    }
    return llvm::none_of(redeclarable->redecls(), [&](auto redecl) {
      return src_mgr.isInSystemHeader(redecl->getLocation());
    });
  };
  if (auto fn = llvm::dyn_cast<clang::FunctionDecl>(decl)) {
    const clang::FunctionDecl *definition = nullptr;
    fn->isDefined(definition);
    if (!use_definition(fn, definition)) {
      return false;
    }
  } else if (auto var = llvm::dyn_cast<clang::VarDecl>(decl)) {
    if (!use_definition(var, var->getDefinition())) {
      return false;
    }
  } else if (auto tag = llvm::dyn_cast<clang::TagDecl>(decl)) {
    if (!use_definition(tag, tag->getDefinition())) {
      return false;
    }
  }
  auto src_loc = decl->getLocation();
  if (auto *spec =
          clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl);
      spec && (spec->getSpecializationKind() ==
                   clang::TSK_ExplicitInstantiationDeclaration ||
               spec->getSpecializationKind() ==
                   clang::TSK_ExplicitInstantiationDefinition)) {
    src_loc = spec->getSpecializedTemplate()->getLocation();
  }
  return !decl->getBeginLoc().isInvalid() &&
         (!decl->isImplicit() || IsAnonymousUnionObject(decl)) &&
         !src_mgr.isInSystemHeader(src_loc) &&
         !src_mgr.isInSystemMacro(src_loc);
}

static clang::QualType StripPointersAndArrays(clang::QualType type) {
  while (type->isPointerType() || type->isReferenceType() ||
         type->isArrayType()) {
    type = type->isArrayType()
               ? clang::QualType(type->getArrayElementTypeNoTypeQual(), 0)
               : type->getPointeeType();
  }
  return type;
}

static bool
HasLibraryInternalArgument(clang::ASTContext &ctx,
                           llvm::ArrayRef<clang::TemplateArgument> args) {
  return llvm::any_of(args, [&](const clang::TemplateArgument &arg) {
    if (arg.getKind() != clang::TemplateArgument::Type) {
      return false;
    }
    auto tag = StripPointersAndArrays(arg.getAsType().getCanonicalType())
                   ->getAsTagDecl();
    return tag && !IsUserDefinedDecl(tag) &&
           clang::isReservedInAllContexts(tag->isReserved(ctx.getLangOpts()));
  });
}

static bool IsInstantiatedInSystemHeader(clang::ASTContext &ctx,
                                         clang::SourceLocation loc) {
  return loc.isValid() && ctx.getSourceManager().isInSystemHeader(
                              ctx.getSourceManager().getExpansionLoc(loc));
}

bool IsLibraryOnlySpecialization(
    const clang::ClassTemplateSpecializationDecl *decl) {
  auto &ctx = decl->getASTContext();
  return IsInstantiatedInSystemHeader(ctx, decl->getPointOfInstantiation()) &&
         HasLibraryInternalArgument(ctx, decl->getTemplateArgs().asArray());
}

bool IsLibraryOnlySpecialization(const clang::FunctionDecl *decl) {
  auto &ctx = decl->getASTContext();
  auto args = decl->getTemplateSpecializationArgs();
  return args &&
         IsInstantiatedInSystemHeader(ctx, decl->getPointOfInstantiation()) &&
         HasLibraryInternalArgument(ctx, args->asArray());
}

bool IsStructLiteral(const clang::Expr *expr) {
  expr = expr->IgnoreImplicit();
  if (auto *cast = clang::dyn_cast<clang::CXXFunctionalCastExpr>(expr)) {
    expr = cast->getSubExpr()->IgnoreImplicit();
  }
  auto *list = clang::dyn_cast<clang::InitListExpr>(expr);
  if (!list) {
    return false;
  }
  auto *syntactic = list->isSyntacticForm() ? list : list->getSyntacticForm();
  if (auto *form = list->getSemanticForm()) {
    list = form;
  }
  auto *record = list->getType()->getAsRecordDecl();
  return record && IsUserDefinedDecl(record) && !list->isTransparent() &&
         syntactic->getNumInits() != 0;
}

bool IsAbstractUserClass(const clang::RecordDecl *decl) {
  auto cxx = llvm::dyn_cast<clang::CXXRecordDecl>(decl);
  auto definition = cxx ? cxx->getDefinition() : nullptr;
  return definition && IsUserDefinedDecl(definition) &&
         definition->isAbstract();
}

bool ExprHasUserDefinedDecl(const clang::Expr *expr) {
  expr = expr->IgnoreParenImpCasts();
  const clang::Decl *decl = nullptr;
  if (const auto *call = llvm::dyn_cast<clang::CallExpr>(expr)) {
    decl = call->getDirectCallee();
  } else if (const auto *ref = llvm::dyn_cast<clang::DeclRefExpr>(expr)) {
    decl = ref->getDecl();
  } else if (const auto *member = llvm::dyn_cast<clang::MemberExpr>(expr)) {
    decl = member->getMemberDecl();
  } else if (const auto *ctor = llvm::dyn_cast<clang::CXXConstructExpr>(expr)) {
    decl = ctor->getConstructor();
  }
  return decl && IsUserDefinedDecl(decl);
}

const clang::NamedDecl *GetFoundMemberDecl(const clang::MemberExpr *expr) {
  auto *member = expr->getMemberDecl();
  if (auto *shadow = llvm::dyn_cast<clang::UsingShadowDecl>(
          expr->getFoundDecl().getDecl());
      shadow && !IsUserDefinedDecl(member)) {
    return shadow;
  }
  return member;
}

llvm::APSInt GetIntegerLiteralValue(const clang::ASTContext &ctx,
                                    const clang::IntegerLiteral *expr,
                                    const clang::QualType *type,
                                    bool char_is_signed) {
  auto value = expr->getValue();
  auto target = type ? *type : expr->getType();
  bool is_signed = false;
  if (target->isBuiltinType() && target->isIntegerType() &&
      !target->isBooleanType()) {
    value = value.zextOrTrunc(ctx.getIntWidth(target));
    is_signed =
        target->isSpecificBuiltinType(clang::BuiltinType::Char_S) ||
                target->isSpecificBuiltinType(clang::BuiltinType::Char_U)
            ? char_is_signed
            : target->isSignedIntegerType();
  }
  return llvm::APSInt(value, !is_signed);
}

bool IsUnsignedArithOp(const clang::BinaryOperator *expr) {
  clang::QualType lhs_type;
  clang::QualType rhs_type;
  bool add_or_mul_op = false;
  if (expr->isCompoundAssignmentOp()) {
    const auto *compound_assign_op =
        clang::cast<clang::CompoundAssignOperator>(expr);
    lhs_type = compound_assign_op->getComputationLHSType();
    rhs_type = compound_assign_op->getComputationResultType();
    add_or_mul_op = expr->getOpcode() <= clang::BO_SubAssign;
  } else {
    lhs_type = expr->getLHS()->getType();
    rhs_type = expr->getRHS()->getType();
    add_or_mul_op = expr->isAdditiveOp() || expr->isMultiplicativeOp();
  }
  return !expr->getType()->isPointerType() && add_or_mul_op &&
         (lhs_type->isUnsignedIntegerType() ||
          rhs_type->isUnsignedIntegerType());
}

bool IsMut(clang::QualType qual_type) {
  return !qual_type.isConstQualified() &&
         !(qual_type->isReferenceType() &&
           qual_type->getPointeeType().isConstQualified());
}

bool RustSizeDivergesFromC(clang::QualType qt) {
  qt = qt.getCanonicalType();
  // Records have Rc<RefCell<>> fields that diverge from the C size
  if (qt->isRecordType()) {
    return true;
  }
  if (auto *arr = qt->getAsArrayTypeUnsafe()) {
    return RustSizeDivergesFromC(arr->getElementType());
  }
  if (qt->isPointerType()) {
    return true;
  }
  return false;
}

std::vector<const clang::FieldDecl *>
GetFieldPath(const clang::ValueDecl *member) {
  std::vector<const clang::FieldDecl *> path;
  if (auto *indirect = clang::dyn_cast<clang::IndirectFieldDecl>(member)) {
    for (auto *link : indirect->chain()) {
      path.push_back(clang::cast<clang::FieldDecl>(link));
    }
  } else {
    path.push_back(clang::cast<clang::FieldDecl>(member));
  }
  return path;
}

bool IsMutatingCall(const clang::CallExpr *expr) {
  if (auto *callee = expr->getDirectCallee()) {
    if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(callee)) {
      return !method->isConst();
    }
  }
  return true;
}

// Calls fn on the defined instantiations of the method templates of decl.
static void ForEachTemplateInstantiation(
    const clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXMethodDecl *)> fn) {
  for (auto d : decl->decls()) {
    if (auto function_template_decl =
            llvm::dyn_cast<clang::FunctionTemplateDecl>(d)) {
      for (auto s : function_template_decl->specializations()) {
        if (auto m = clang::dyn_cast<clang::CXXMethodDecl>(s);
            m && m->getDefinition() && !IsLibraryOnlySpecialization(m)) {
          fn(m);
        }
      }
    }
  }
}

void ForEachTemplateInstantiatedMethod(
    const clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXMethodDecl *)> fn) {
  ForEachTemplateInstantiation(decl, [&](clang::CXXMethodDecl *method) {
    if (!clang::isa<clang::CXXConstructorDecl>(method)) {
      fn(method);
    }
  });
}

void ForEachMethod(const clang::CXXRecordDecl *decl,
                   llvm::function_ref<void(clang::CXXMethodDecl *)> fn) {
  for (auto *method : decl->methods()) {
    fn(method);
  }
  ForEachTemplateInstantiatedMethod(decl, fn);
}

const char *GetIncDecMethod(clang::UnaryOperatorKind opcode) {
  switch (opcode) {
  case clang::UO_PostInc:
    return "postfix_inc";
  case clang::UO_PostDec:
    return "postfix_dec";
  case clang::UO_PreInc:
    return "prefix_inc";
  case clang::UO_PreDec:
    return "prefix_dec";
  default:
    return nullptr;
  }
}

bool IsOverloadedMethod(const clang::CXXMethodDecl *decl) {
  if (decl->getTemplateSpecializationArgs() != nullptr &&
      IsUserDefinedDecl(decl)) {
    return true;
  }
  const auto method_name = decl->getNameAsString();
  const auto *record = decl->getParent();
  return std::count_if(record->method_begin(), record->method_end(),
                       [&method_name](const auto *method) {
                         return method->getNameAsString() == method_name;
                       }) > 1;
}

unsigned GetMethodIndex(const clang::CXXMethodDecl *decl) {
  const clang::Decl *key = decl->getCanonicalDecl();
  if (auto *tmpl = decl->getPrimaryTemplate()) {
    key = tmpl->getCanonicalDecl();
  }
  unsigned index = 0;
  for (auto *d : decl->getParent()->decls()) {
    if (clang::isa<clang::CXXMethodDecl, clang::FunctionTemplateDecl>(d)) {
      ++index;
      if (d->getCanonicalDecl() == key) {
        return index;
      }
    }
  }
  assert(false && "method not found in its record");
  return 0;
}

const char *GetCopyOrMoveName(const clang::CXXMethodDecl *method) {
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method)) {
    if (ctor->isCopyConstructor()) {
      return "copy_from";
    }
    if (ctor->isMoveConstructor()) {
      return "move_from";
    }
    if (ctor->isDefaultConstructor() && ctor->getNumParams() == 0) {
      return "default_constructor";
    }
    return nullptr;
  }
  if (method->isCopyAssignmentOperator()) {
    return "copy_assign";
  }
  if (method->isMoveAssignmentOperator()) {
    return "move_assign";
  }
  return nullptr;
}

bool CanUseCopyOrMoveName(const clang::CXXMethodDecl *decl,
                          const std::string &name) {
  const auto *record = decl->getParent();
  bool is_unique_member =
      std::count_if(record->method_begin(), record->method_end(),
                    [&name](const clang::CXXMethodDecl *method) {
                      const char *method_name = GetCopyOrMoveName(method);
                      return !method->isDeleted() && method_name &&
                             method_name == name;
                    }) == 1;
  return is_unique_member && !HasMethodNamed(record, name);
}

static bool IsTranslatedCopyAssignment(const clang::CXXMethodDecl *method);

static bool IsTranslatedMoveAssignment(const clang::CXXMethodDecl *method);

static bool IsTranslatedSpecialMember(const clang::CXXMethodDecl *method) {
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method)) {
    if (ctor->isDefaultConstructor()) {
      return !ctor->getParent()->isUnion() &&
             IsConvertibleDefaultConstructor(ctor);
    }
    return IsConvertibleCopyOrMoveConstructor(ctor);
  }
  return method->isCopyAssignmentOperator()
             ? IsTranslatedCopyAssignment(method)
             : IsTranslatedMoveAssignment(method);
}

static bool IsUserWrittenMember(const clang::CXXMethodDecl *method) {
  if (!method->isUserProvided() || !IsUserDefinedDecl(method)) {
    return false;
  }
  auto *definition = method->getDefinition();
  return !definition || !definition->isDefaulted();
}

bool HasUserCopyConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx || !cxx->hasDefinition()) {
    return false;
  }
  auto has = [](clang::QualType type) {
    auto *record = type->getBaseElementTypeUnsafe()->getAsRecordDecl();
    return record && HasUserCopyConstructor(record);
  };
  // A library type, such as std::vector<T>, copies the objects of its type
  // arguments.
  if (!IsUserDefinedDecl(cxx)) {
    auto *spec = clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(cxx);
    return spec && llvm::any_of(spec->getTemplateArgs().asArray(),
                                [&](const clang::TemplateArgument &arg) {
                                  return arg.getKind() ==
                                             clang::TemplateArgument::Type &&
                                         has(arg.getAsType());
                                });
  }
  return llvm::any_of(cxx->ctors(),
                      [](const clang::CXXConstructorDecl *ctor) {
                        return ctor->isCopyConstructor() &&
                               IsUserWrittenMember(ctor);
                      }) ||
         llvm::any_of(cxx->bases(),
                      [&](const auto &base) { return has(base.getType()); }) ||
         llvm::any_of(cxx->fields(), [&](const clang::FieldDecl *field) {
           return has(field->getType());
         });
}

const clang::CXXRecordDecl *GetOperatorRecord(const clang::FunctionDecl *fn) {
  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(fn)) {
    return method->getParent();
  }
  return fn->getNumParams() == 2 ? fn->getParamDecl(0)
                                       ->getType()
                                       .getNonReferenceType()
                                       ->getAsCXXRecordDecl()
                                 : nullptr;
}

clang::QualType GetOperatorRhsType(const clang::FunctionDecl *fn) {
  return fn->getParamDecl(fn->getNumParams() - 1)
      ->getType()
      .getNonReferenceType()
      .getUnqualifiedType()
      .getCanonicalType();
}

static constexpr clang::OverloadedOperatorKind kBinaryTraitOperators[] = {
    clang::OO_EqualEqual,
    clang::OO_ExclaimEqual,
    clang::OO_Less,
    clang::OO_Greater,
    clang::OO_LessEqual,
    clang::OO_GreaterEqual,
    clang::OO_Spaceship,
    clang::OO_Star,
    clang::OO_Slash,
    clang::OO_Percent,
    clang::OO_Plus,
    clang::OO_Minus,
    clang::OO_LessLess,
    clang::OO_GreaterGreater,
    clang::OO_Amp,
    clang::OO_Caret,
    clang::OO_Pipe,
    clang::OO_AmpAmp,
    clang::OO_PipePipe,
    clang::OO_Comma,
    clang::OO_ArrowStar,
    clang::OO_Subscript,
    clang::OO_StarEqual,
    clang::OO_SlashEqual,
    clang::OO_PercentEqual,
    clang::OO_PlusEqual,
    clang::OO_MinusEqual,
    clang::OO_LessLessEqual,
    clang::OO_GreaterGreaterEqual,
    clang::OO_AmpEqual,
    clang::OO_CaretEqual,
    clang::OO_PipeEqual};

bool IsBinaryTraitOperator(const clang::FunctionDecl *fn) {
  if (!llvm::is_contained(kBinaryTraitOperators, fn->getOverloadedOperator())) {
    return false;
  }
  return fn->getNumParams() ==
         (clang::isa<clang::CXXMethodDecl>(fn) &&
                  !clang::cast<clang::CXXMethodDecl>(fn)->isStatic()
              ? 1u
              : 2u);
}

std::vector<clang::QualType>
GetOperatorOperandTypes(const clang::CXXRecordDecl *decl) {
  auto &ctx = decl->getASTContext();
  clang::QualType self = ctx.getCanonicalTagType(decl);
  std::vector<clang::QualType> types;
  auto add = [&](const clang::NamedDecl *found) {
    auto *fn = clang::dyn_cast_or_null<clang::FunctionDecl>(found);
    if (!fn || !IsBinaryTraitOperator(fn) || fn->isDeleted()) {
      return;
    }
    auto *record = GetOperatorRecord(fn);
    auto other = GetOperatorRhsType(fn);
    if (!record || record->getCanonicalDecl() != decl->getCanonicalDecl()) {
      if (clang::isa<clang::CXXMethodDecl>(fn) ||
          (record && IsUserDefinedDecl(record)) || other != self) {
        return;
      }
      other = fn->getParamDecl(0)
                  ->getType()
                  .getNonReferenceType()
                  .getUnqualifiedType()
                  .getCanonicalType();
    }
    if (other != self && !llvm::is_contained(types, other)) {
      types.push_back(other);
    }
  };
  for (auto *method : decl->methods()) {
    add(method);
  }
  for (auto *friend_decl : decl->friends()) {
    add(friend_decl->getFriendDecl());
  }
  for (auto op : kBinaryTraitOperators) {
    for (auto *found : decl->getEnclosingNamespaceContext()->lookup(
             ctx.DeclarationNames.getCXXOperatorName(op))) {
      add(found);
    }
  }
  return types;
}

const RecordTrait *GetRecordTrait(const clang::CXXMethodDecl *method) {
  method = method->getCanonicalDecl();
  if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(method)) {
    return IsConvertedDestructor(dtor) && !dtor->getParent()->isAbstract()
               ? &kDestructible
               : nullptr;
  }
  const char *name = GetCopyOrMoveName(method);
  auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method);
  if (!name || method->isDeleted() || method->isVirtual() ||
      (!ctor && !CanUseCopyOrMoveName(method, name)) ||
      (!IsUserWrittenMember(method) && !IsTranslatedSpecialMember(method))) {
    return nullptr;
  }
  if (!ctor && !method->getReturnType()->isLValueReferenceType()) {
    return nullptr;
  }
  if (ctor && ctor->isDefaultConstructor()) {
    return &kDefaultConstructible;
  }
  auto param = method->getParamDecl(0)->getType();
  bool is_copy =
      ctor ? ctor->isCopyConstructor() : method->isCopyAssignmentOperator();
  if (!param->isReferenceType() ||
      param.getNonReferenceType().isConstQualified() != is_copy) {
    return nullptr;
  }
  if (ctor) {
    return is_copy ? &kCopyConstructible : &kMoveConstructible;
  }
  return is_copy ? &kCopyAssignable : &kMoveAssignable;
}

bool IsConstructibleFromConstructor(const clang::FunctionDecl *decl) {
  auto *ctor = clang::dyn_cast_or_null<clang::CXXConstructorDecl>(decl);
  if (!ctor || ctor->isDeleted() || ctor->isVariadic() ||
      ctor->getNumParams() == 0 || GetRecordTrait(ctor)) {
    return false;
  }
  auto *record = ctor->getParent();
  return IsUserDefinedDecl(record) && !record->isLambda() &&
         !record->isAbstract() && !record->isDependentContext() &&
         !record->isUnion();
}

const clang::ParmVarDecl *GetCopyOrMoveSource(const clang::FunctionDecl *decl) {
  auto *method = clang::dyn_cast<clang::CXXMethodDecl>(decl);
  auto *trait = method ? GetRecordTrait(method) : nullptr;
  if (trait != &kCopyConstructible && trait != &kMoveConstructible &&
      trait != &kCopyAssignable && trait != &kMoveAssignable) {
    return nullptr;
  }
  return DefinitionParameters(decl)[0];
}

bool IsDerivedCopyOrMove(const clang::CXXMethodDecl *method) {
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method);
      ctor && ctor->isDefaultConstructor()) {
    return false;
  }
  return !method->isUserProvided() && GetRecordTrait(method);
}

std::vector<const char *> GetDerivedCopyOrMoves(const clang::RecordDecl *decl) {
  std::vector<const char *> methods;
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl)) {
    for (auto *method : cxx->methods()) {
      if (IsDerivedCopyOrMove(method)) {
        methods.push_back(GetRecordTrait(method)->method);
      }
    }
  }
  return methods;
}

bool IsUserDefinedCopyConstructor(const clang::CXXConstructorDecl *ctor) {
  return ctor->isCopyConstructor() && ctor->isUserProvided() &&
         IsUserDefinedDecl(ctor);
}

bool IsConvertibleCopyOrMoveConstructor(const clang::CXXConstructorDecl *ctor) {
  return IsConvertibleCopyConstructor(ctor) ||
         IsConvertibleMoveConstructor(ctor);
}

static bool
IsConvertibleImplicitMemberParent(const clang::CXXRecordDecl *decl) {
  return IsUserDefinedDecl(decl) && !decl->isAbstract() &&
         decl->getNumBases() == 0;
}

// Whether a base, or a base of it, has a copy or move member that the user
// wrote.
static bool HasUserCopyOrMoveBases(const clang::CXXRecordDecl *decl) {
  return llvm::any_of(decl->bases(), [](const clang::CXXBaseSpecifier &base) {
    auto *record = base.getType()->getAsCXXRecordDecl();
    return !record || HasUserCopyOrMoveBases(record) ||
           llvm::any_of(record->methods(), [](auto *method) {
             auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method);
             return IsUserWrittenMember(method) &&
                    (ctor ? ctor->isCopyOrMoveConstructor()
                          : method->isCopyAssignmentOperator() ||
                                method->isMoveAssignmentOperator());
           });
  });
}

// Whether the defaulted copy and move members of decl are translated. A type
// without Clone translates them even with bases, which are traits without
// state, as long as copying or moving the bases runs no user code.
static bool IsConvertibleCopyOrMoveParent(const clang::CXXRecordDecl *decl) {
  return IsConvertibleImplicitMemberParent(decl) ||
         (IsUserDefinedDecl(decl) && !decl->isAbstract() &&
          HasUserCopyConstructor(decl) && !HasUserCopyOrMoveBases(decl));
}

bool IsConvertibleCopyConstructor(const clang::CXXConstructorDecl *ctor) {
  if (!ctor->isCopyConstructor() || ctor->isDeleted()) {
    return false;
  }
  return IsUserDefinedCopyConstructor(ctor) ||
         (!ctor->isUserProvided() &&
          IsConvertibleCopyOrMoveParent(ctor->getParent()) &&
          HasUserCopyConstructor(ctor->getParent()));
}

bool IsConvertibleDefaultConstructor(const clang::CXXConstructorDecl *ctor) {
  auto *parent = ctor->getParent();
  return ctor->isDefaultConstructor() && !ctor->isUserProvided() &&
         !ctor->isDeleted() && IsUserDefinedDecl(parent) &&
         !parent->isAbstract() && !ctor->isTrivial();
}

// Whether moving a field of decl isn't a copy: the field is a record with a
// move_from method, or a library type that moves its contents (e.g.,
// std::deque).
static bool HasFieldWithMoveFrom(const clang::RecordDecl *decl) {
  return llvm::any_of(decl->fields(), [](const clang::FieldDecl *field) {
    auto *record =
        field->getType()->getBaseElementTypeUnsafe()->getAsCXXRecordDecl();
    if (!record) {
      return false;
    }
    if (!IsUserDefinedDecl(record)) {
      return !record->hasTrivialMoveConstructor();
    }
    return HasMoveFromConstructor(record);
  });
}

// Whether a defaulted move constructor of decl isn't a copy by Clone.
static bool NeedsDefaultedMoveConstructor(const clang::CXXRecordDecl *decl) {
  return !HasDefaultedCopyConstructor(decl) || HasFieldWithMoveFrom(decl) ||
         HasUserCopyConstructor(decl);
}

bool IsConvertibleMoveConstructor(const clang::CXXConstructorDecl *ctor) {
  auto *parent = ctor->getParent();
  if (!ctor->isMoveConstructor() || ctor->isDeleted()) {
    return false;
  }
  if (ctor->isUserProvided()) {
    return IsConvertibleImplicitMemberParent(parent);
  }
  return IsConvertibleCopyOrMoveParent(parent) &&
         NeedsDefaultedMoveConstructor(parent);
}

bool MovesRuleArg(clang::Expr *expr, unsigned arg_idx, clang::Expr *arg,
                  TranslationRule::Access access) {
  auto param_type = GetParamType(expr, arg_idx);
  bool moved = access == TranslationRule::Access::kTake ||
               (access == TranslationRule::Access::kMove && param_type &&
                (*param_type)->isRValueReferenceType());
  return moved && !clang::isa<clang::MaterializeTemporaryExpr>(arg);
}

static bool IsOneArgumentConstructor(const clang::CXXConstructorDecl *ctor) {
  return !ctor->isCopyOrMoveConstructor() && !ctor->isImplicit() &&
         !ctor->isDeleted() && ctor->hasBody() && ctor->getNumParams() == 1 &&
         ctor->isConvertingConstructor(/*AllowExplicit=*/true);
}

void ForEachConvertingConstructor(
    clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXConstructorDecl *)> fn) {
  for (auto *ctor : decl->ctors()) {
    if (IsOneArgumentConstructor(ctor)) {
      fn(ctor);
    }
  }
  for (auto *ctor : GetTemplateInstantiatedCtors(decl)) {
    if (IsOneArgumentConstructor(ctor)) {
      fn(ctor);
    }
  }
}

bool IsImplicitConversionOperator(const clang::CXXMethodDecl *method) {
  auto *conversion = clang::dyn_cast<clang::CXXConversionDecl>(method);
  return conversion && !conversion->isExplicit() && !conversion->isDeleted() &&
         conversion->hasBody() &&
         !conversion->getConversionType()->isReferenceType();
}

bool HasImplicitConversions(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx || !IsUserDefinedDecl(cxx)) {
    return false;
  }
  bool found = false;
  ForEachConvertingConstructor(
      const_cast<clang::CXXRecordDecl *>(cxx),
      [&](clang::CXXConstructorDecl *) { found = true; });
  ForEachMethod(cxx, [&](clang::CXXMethodDecl *method) {
    found = found || IsImplicitConversionOperator(method);
  });
  return found;
}

bool HasMoveFromConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  return cxx && llvm::any_of(cxx->ctors(), [](auto *ctor) {
           return IsConvertibleMoveConstructor(ctor) &&
                  CanUseCopyOrMoveName(ctor, "move_from");
         });
}

bool MovesFromArg(clang::Expr *expr, unsigned arg_idx, clang::Expr *arg) {
  auto param_type = GetParamType(expr, arg_idx);
  return param_type && (*param_type)->isRValueReferenceType() &&
         !(*param_type)->getPointeeType().isConstQualified() &&
         !clang::isa<clang::MaterializeTemporaryExpr>(arg);
}

// Whether move assigning a field of decl isn't a copy: the field is a record
// with a move_assign method, or a library type that moves its contents.
static bool HasFieldWithMoveAssign(const clang::RecordDecl *decl) {
  return llvm::any_of(decl->fields(), [](const clang::FieldDecl *field) {
    auto *record =
        field->getType()->getBaseElementTypeUnsafe()->getAsCXXRecordDecl();
    if (!record) {
      return false;
    }
    if (!IsUserDefinedDecl(record)) {
      return !record->hasTrivialMoveAssignment();
    }
    return llvm::any_of(record->methods(), [](auto *method) {
      return IsTranslatedMoveAssignment(method);
    });
  });
}

// Whether a defaulted move assignment of decl isn't a copy assignment.
static bool NeedsDefaultedMoveAssignment(const clang::CXXRecordDecl *decl) {
  return !decl->canPassInRegisters() || !HasDefaultedCopyAssignment(decl) ||
         HasFieldWithMoveAssign(decl);
}

bool IsConvertibleMoveAssignment(const clang::CXXMethodDecl *method) {
  auto *parent = method->getParent();
  if (!method->isMoveAssignmentOperator() || method->isUserProvided() ||
      method->isDeleted() || !IsConvertibleCopyOrMoveParent(parent)) {
    return false;
  }
  return NeedsDefaultedMoveAssignment(parent);
}

static bool IsTranslatedMoveAssignment(const clang::CXXMethodDecl *method) {
  if (!method->isMoveAssignmentOperator() || method->isDeleted() ||
      method->isVirtual()) {
    return false;
  }
  return (method->isUserProvided() && IsUserDefinedDecl(method) &&
          method->hasBody()) ||
         IsConvertibleMoveAssignment(method);
}

static bool IsTranslatedCopyAssignment(const clang::CXXMethodDecl *method) {
  if (!method->isCopyAssignmentOperator() || method->isDeleted() ||
      method->isVirtual()) {
    return false;
  }
  return (method->isUserProvided() && IsUserDefinedDecl(method) &&
          method->hasBody()) ||
         IsConvertibleCopyAssignment(method);
}

bool HasCopyAssignOperator(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  return cxx && llvm::any_of(cxx->methods(), [](auto *method) {
           return IsTranslatedCopyAssignment(method) &&
                  CanUseCopyOrMoveName(method, "copy_assign");
         });
}

bool HasMoveAssignOperator(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  return cxx && llvm::any_of(cxx->methods(), [](auto *method) {
           return IsTranslatedMoveAssignment(method) &&
                  CanUseCopyOrMoveName(method, "move_assign");
         });
}

// Whether a defaulted copy assignment of decl isn't an assignment of a clone
// of the source, which runs the copy constructors of the record and of its
// fields: when the record has a copy constructor, or a field (or element of
// an array field) has a copy assignment operator.
static bool NeedsDefaultedCopyAssignment(const clang::CXXRecordDecl *decl) {
  return !decl->canPassInRegisters() || GetUserDefinedCopyConstructor(decl) ||
         llvm::any_of(decl->fields(), [](const clang::FieldDecl *field) {
           auto *record =
               field->getType()->getBaseElementTypeUnsafe()->getAsRecordDecl();
           return record && HasCopyAssignOperator(record);
         });
}

bool IsConvertibleCopyAssignment(const clang::CXXMethodDecl *method) {
  auto *parent = method->getParent();
  if (!method->isCopyAssignmentOperator() || method->isUserProvided() ||
      method->isDeleted() || !method->hasBody() ||
      !IsConvertibleCopyOrMoveParent(parent)) {
    return false;
  }
  return NeedsDefaultedCopyAssignment(parent);
}

bool IsConvertibleImplicitMember(const clang::CXXMethodDecl *method) {
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method)) {
    return IsConvertibleMoveConstructor(ctor) ||
           (!ctor->isUserProvided() && (IsConvertibleCopyConstructor(ctor) ||
                                        IsConvertibleDefaultConstructor(ctor)));
  }
  return IsConvertibleMoveAssignment(method) ||
         IsConvertibleCopyAssignment(method);
}

bool IsConvertedConstructor(const clang::CXXConstructorDecl *decl) {
  if (decl->isOutOfLine() ||
      (decl->isImplicit() && !IsConvertibleImplicitMember(decl))) {
    return false;
  }
  return !decl->isCopyOrMoveConstructor() || decl->isUserProvided() ||
         decl->hasBody();
}

bool IsDefaultedMoveConstructor(const clang::CXXConstructorDecl *ctor) {
  return ctor->isMoveConstructor() && !ctor->isUserProvided() &&
         IsUserDefinedDecl(ctor->getParent());
}

clang::CXXConstructorDecl *
GetUserDefinedCopyConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return nullptr;
  }
  for (auto *ctor : cxx->ctors()) {
    if (IsUserDefinedCopyConstructor(ctor) && ctor->getDefinition()) {
      return ctor;
    }
  }
  return nullptr;
}

bool HasDefaultedCopyConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return true;
  }
  for (const auto *ctor : cxx->ctors()) {
    if (ctor->isCopyConstructor() && ctor->isUserProvided()) {
      return false;
    }
  }
  return HasCallableCopyConstructor(cxx);
}

bool IsTriviallyCopyable(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return true;
  }
  return cxx->isTriviallyCopyable();
}

bool RecordHasOnlyReferenceFields(const clang::RecordDecl *decl) {
  for (auto *field : decl->fields()) {
    if (!field->getType()->isReferenceType()) {
      return false;
    }
  }
  return true;
}

bool HasDefaultedCopyAssignment(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return true;
  }
  for (const auto *method : cxx->methods()) {
    if (method->isCopyAssignmentOperator()) {
      return !method->isUserProvided() && !method->isDeleted();
    }
  }
  return true;
}

bool HasCallableCopyConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return true;
  }
  if (cxx->hasUserDeclaredCopyConstructor()) {
    return std::ranges::any_of(cxx->ctors(), [](const auto *ctor) {
      return ctor->isCopyConstructor() && !ctor->isDeleted() &&
             ctor->getDefinition();
    });
  }
  if (cxx->defaultedCopyConstructorIsDeleted() ||
      std::ranges::any_of(cxx->ctors(), [](const auto *ctor) {
        return ctor->isCopyConstructor() && ctor->isDeleted();
      })) {
    return false;
  }
  auto &ctx = cxx->getASTContext();
  return std::ranges::all_of(cxx->fields(), [&](const clang::FieldDecl *f) {
    auto *record = ctx.getBaseElementType(f->getType())->getAsCXXRecordDecl();
    return !record || !IsUserDefinedDecl(record) ||
           HasCallableCopyConstructor(record);
  });
}

bool IsRValueConvertingConstructor(const clang::CXXConstructorDecl *ctor) {
  return !ctor->isCopyOrMoveConstructor() &&
         !IsUserDefinedDecl(ctor->getParent()) &&
         ctor->isConvertingConstructor(false) && ctor->getNumParams() == 1 &&
         ctor->getParamDecl(0)->getType()->isRValueReferenceType();
}

bool MethodNeedsMutableReceiver(const clang::CXXMethodDecl *method) {
  return !method->isConst();
}

bool IsPassThroughConstructor(const clang::CXXConstructorDecl *ctor) {
  return !IsConvertibleCopyOrMoveConstructor(ctor) &&
         (ctor->isCopyOrMoveConstructor() ||
          IsRValueConvertingConstructor(ctor));
}

bool UsesReturnSlot(clang::QualType type) {
  auto *record = type->getAsCXXRecordDecl();
  if (!record || !record->hasDefinition() || record->isLambda()) {
    return false;
  }
  if (IsUserDefinedDecl(record)) {
    return !record->canPassInRegisters();
  }
  auto *traits = RuleRegistry::GetMappedTypeTraits(record);
  return traits && !llvm::is_contained(*traits, kTriviallyCopyable.name);
}

bool RequirementBuildsInStorage(const clang::FunctionDecl *method) {
  auto *body = clang::cast<clang::CompoundStmt>(method->getBody());
  if (clang::isa<clang::DeclStmt>(body->body_front())) {
    return true;
  }
  auto result = method->getReturnType();
  auto pattern = method->getTemplateInstantiationPattern()->getReturnType();
  return (pattern->isDependentType() && !pattern->isReferenceType()) ||
         (!result->isVoidType() && !result->isReferenceType() &&
          !result.isTriviallyCopyableType(method->getASTContext()));
}

bool IsReturnSlotCall(const clang::Expr *expr) {
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  if (!call || !call->isPRValue()) {
    return false;
  }
  if (auto *callee = call->getDirectCallee();
      callee && RuleRegistry::GetEnclosingRequirement(callee)) {
    return RequirementBuildsInStorage(callee);
  }
  if (!UsesReturnSlot(call->getType())) {
    return false;
  }
  auto *callee = call->getDirectCallee();
  return !callee || IsUserDefinedDecl(callee);
}

bool IsSlotRuleCall(const clang::Expr *expr) {
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  auto *callee = call ? call->getDirectCallee() : nullptr;
  return callee && call->isPRValue() && !IsUserDefinedDecl(callee) &&
         RuleRegistry::ReturnsInSlot(callee->getASTContext(), call);
}

static bool IsStorageConstructor(const clang::CXXConstructorDecl *ctor) {
  auto *parent = ctor->getParent();
  if (parent->isLambda() || !IsUserDefinedDecl(parent)) {
    return false;
  }
  if (ctor->isCopyOrMoveConstructor()) {
    return IsConvertibleCopyOrMoveConstructor(ctor);
  }
  return (ctor->isUserProvided() || IsConvertibleDefaultConstructor(ctor)) &&
         !ConstructsDefaultValue(ctor);
}

static bool IsStorageConstruct(const clang::CXXConstructExpr *expr) {
  return !expr->isElidable() && !expr->getType()->isArrayType() &&
         IsStorageConstructor(expr->getConstructor());
}

static bool IsStorageArrayConstruct(const clang::CXXConstructExpr *expr) {
  return expr->getType()->isConstantArrayType() &&
         IsStorageConstructor(expr->getConstructor());
}

const clang::InitListExpr *GetSemanticForm(const clang::InitListExpr *list) {
  if (auto *semantic = list->getSemanticForm()) {
    return semantic;
  }
  return list;
}

bool IsStorageInitList(const clang::InitListExpr *list) {
  if (list->isTransparent() || IsInitExprOfStringLiteral(list)) {
    return false;
  }
  if (list->getType()->isConstantArrayType()) {
    return true;
  }
  auto *record = list->getType()->getAsRecordDecl();
  return record && !record->isUnion() && IsUserDefinedDecl(record);
}

namespace {
class StorageTarget : public clang::ConstStmtVisitor<StorageTarget, bool> {
public:
  bool VisitStmt(const clang::Stmt *) { return false; }

  bool VisitParenExpr(const clang::ParenExpr *expr) {
    return Visit(expr->getSubExpr());
  }

  bool VisitExprWithCleanups(const clang::ExprWithCleanups *expr) {
    return Visit(expr->getSubExpr());
  }

  bool VisitCXXBindTemporaryExpr(const clang::CXXBindTemporaryExpr *expr) {
    return Visit(expr->getSubExpr());
  }

  bool VisitCXXDefaultInitExpr(const clang::CXXDefaultInitExpr *expr) {
    return Visit(expr->getExpr());
  }

  bool VisitCastExpr(const clang::CastExpr *expr) {
    return (expr->getCastKind() == clang::CK_ConstructorConversion ||
            expr->getCastKind() == clang::CK_UserDefinedConversion ||
            (expr->getCastKind() == clang::CK_NoOp && expr->isPRValue() &&
             expr->getSubExpr()->isPRValue())) &&
           Visit(expr->getSubExpr());
  }

  bool VisitBinComma(const clang::BinaryOperator *expr) {
    return Visit(expr->getRHS());
  }

  bool VisitConditionalOperator(const clang::ConditionalOperator *expr) {
    return expr->isPRValue() && expr->getType()->isRecordType() &&
           (Visit(expr->getTrueExpr()) || Visit(expr->getFalseExpr()));
  }

  bool VisitCXXConstructExpr(const clang::CXXConstructExpr *expr) {
    if (expr->isElidable()) {
      return Visit(expr->getArg(0)->IgnoreImplicit());
    }
    return IsStorageConstruct(expr) || IsStorageArrayConstruct(expr) ||
           RuleRegistry::ReturnsInSlot(expr->getConstructor()->getASTContext(),
                                       expr);
  }

  bool VisitInitListExpr(const clang::InitListExpr *expr) {
    auto *list = GetSemanticForm(expr);
    if (list->isTransparent()) {
      return Visit(list->getInit(0));
    }
    if (!IsStorageInitList(list)) {
      return false;
    }
    return llvm::any_of(list->inits(),
                        [&](const clang::Expr *init) { return Visit(init); }) ||
           (list->hasArrayFiller() && Visit(list->getArrayFiller()));
  }

  bool VisitArrayInitLoopExpr(const clang::ArrayInitLoopExpr *expr) {
    return Visit(expr->getSubExpr());
  }

  bool VisitCallExpr(const clang::CallExpr *expr) {
    return IsReturnSlotCall(expr) || IsSlotRuleCall(expr);
  }
};
} // namespace

bool BuildsInStorage(const clang::Expr *expr) {
  return StorageTarget().Visit(expr);
}

const clang::Expr *
GetTemporaryPlacementInitializer(const clang::ASTContext &ctx,
                                 const clang::Expr *temporary,
                                 clang::QualType type) {
  auto *init = temporary->IgnoreImplicit();
  if (!BuildsInStorage(init) ||
      !ctx.hasSameUnqualifiedType(init->getType(), type)) {
    return nullptr;
  }
  return init;
}

bool IsConvertibleCXXRecordDecl(const clang::CXXRecordDecl *decl) {
  return decl->isThisDeclarationADefinition() && !decl->isDependentContext() &&
         !decl->isInvalidDecl();
}

bool IsConvertibleCXXMethodDecl(const clang::CXXMethodDecl *decl) {
  if (auto *dtor = llvm::dyn_cast<clang::CXXDestructorDecl>(decl)) {
    return IsConvertedDestructor(dtor);
  }
  return !decl->isImplicit() || IsComparisonOperator(decl) ||
         IsConvertibleImplicitMember(decl);
}

bool IsConvertibleFunctionDecl(const clang::FunctionDecl *decl) {
  return decl->hasBody() && decl->isThisDeclarationADefinition();
}

bool IsStdDecl(const clang::NamedDecl *decl, llvm::StringRef name) {
  return decl && decl->isInStdNamespace() && decl->getIdentifier() &&
         decl->getName() == name;
}

bool IsUniquePtr(clang::QualType type) {
  return IsStdDecl(type.getNonReferenceType()->getAsCXXRecordDecl(),
                   "unique_ptr");
}

bool IsCallToOstream(clang::CallExpr *expr) {
  auto *op = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
  return op &&
         op->getOperator() == clang::OverloadedOperatorKind::OO_LessLess &&
         IsStdDecl(expr->getType()->getAsCXXRecordDecl(), "basic_ostream");
}

bool IsCDecl(const clang::NamedDecl *decl, llvm::StringRef name) {
  auto *function = clang::dyn_cast_or_null<clang::FunctionDecl>(decl);
  return function && function->isExternC() && function->getIdentifier() &&
         function->getName() == name;
}

bool IsStdFunction(const clang::Expr *expr, llvm::StringRef name) {
  expr = expr->IgnoreUnlessSpelledInSource();
  const clang::NamedDecl *decl = nullptr;
  if (auto *call = clang::dyn_cast<clang::CallExpr>(expr)) {
    decl = call->getDirectCallee();
  } else if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(expr)) {
    decl = clang::dyn_cast<clang::FunctionDecl>(ref->getDecl());
  }
  return IsStdDecl(decl, name);
}

bool IsAsciiStringLiteral(const clang::StringLiteral *str) {
  for (unsigned char c : str->getString()) {
    if (c > 0x7F) {
      return false;
    }
  }
  return true;
}

bool IsLiteral(const clang::Expr *expr) {
  expr = expr->IgnoreParenImpCasts();
  return clang::isa<clang::IntegerLiteral, clang::FloatingLiteral,
                    clang::StringLiteral, clang::CharacterLiteral,
                    clang::CXXBoolLiteralExpr, clang::FixedPointLiteral,
                    clang::ImaginaryLiteral>(expr);
}

bool IsInitExprOfStringLiteral(const clang::InitListExpr *expr) {
  auto type = expr->getType();
  return expr->getNumInits() == 1 && type->isArrayType() &&
         type->getArrayElementTypeNoTypeQual()->isCharType() &&
         clang::isa<clang::StringLiteral>(
             expr->getInit(0)->IgnoreParenImpCasts());
}

std::vector<clang::CXXConstructorDecl *>
GetTemplateInstantiatedCtors(clang::CXXRecordDecl *decl) {
  std::vector<clang::CXXConstructorDecl *> out;
  ForEachTemplateInstantiation(decl, [&](clang::CXXMethodDecl *method) {
    if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(method)) {
      out.push_back(ctor);
    }
  });
  return out;
}

unsigned GetNumberOfConvertingCtors(clang::CXXRecordDecl *decl) {
  return llvm::count_if(decl->ctors(),
                        [](const clang::CXXConstructorDecl *c) {
                          return !c->isCopyOrMoveConstructor() &&
                                 !c->isImplicit();
                        }) +
         GetTemplateInstantiatedCtors(decl).size();
}

unsigned GetCtorIndex(clang::CXXConstructorDecl *ctor) {
  static std::unordered_map<std::string, std::vector<std::string>>
      index_per_record;
  auto &vec = index_per_record[GetID(ctor->getParent())];
  auto id = GetID(ctor);

  auto it = std::find(vec.begin(), vec.end(), id);
  if (it == vec.end()) {
    vec.push_back(id);
    return vec.size();
  }
  return static_cast<unsigned>(std::distance(vec.begin(), it) + 1);
}

const RecordTrait *GetMethodTrait(const clang::FunctionDecl *decl) {
  auto *method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(decl);
  return method && !clang::isa<clang::CXXConstructorDecl>(method)
             ? GetRecordTrait(method)
             : nullptr;
}

bool IsReferenceToObject(clang::QualType type) {
  if (!type->isReferenceType()) {
    return false;
  }
  auto pointee = type->getPointeeType();
  auto *record = pointee->getAsCXXRecordDecl();
  return !pointee->isFunctionType() && !pointee->isArrayType() &&
         !IsVaListType(pointee) && !(record && IsAbstractUserClass(record));
}

bool ImplementsConstructor(clang::QualType type) {
  if (IsVaListType(type.getNonReferenceType())) {
    return false;
  }
  type = type.getNonReferenceType().getCanonicalType();
  if (type->isArithmeticType() && !type->isEnumeralType()) {
    return true;
  }
  if (type->isPointerType()) {
    return ImplementsConstructor(type->getPointeeType());
  }
  auto *record = type->getAsCXXRecordDecl();
  return record && record->isCompleteDefinition() &&
         IsUserDefinedDecl(record) && !record->isLambda() &&
         !record->isAbstract() && !record->isUnion() &&
         !record->isDependentContext();
}

bool UsesPointerMarker(clang::QualType type) {
  return type->isPointerType() && ImplementsConstructor(type) &&
         !type->getPointeeType().isVolatileQualified();
}

std::optional<std::string> GetInitMethod(const clang::FunctionDecl *decl) {
  auto *ctor = clang::dyn_cast_or_null<clang::CXXConstructorDecl>(decl);
  if (!ctor || IsDerivedCopyOrMove(ctor) ||
      (!GetRecordTrait(ctor) && !IsConstructibleFromConstructor(ctor))) {
    return std::nullopt;
  }
  if (ctor->getPrimaryTemplate()) {
    return std::format(
        "constructor_{}_{}", GetDeclaredCtorIndex(ctor),
        GetCtorIndex(const_cast<clang::CXXConstructorDecl *>(ctor)));
  }
  return std::format("constructor_{}", GetDeclaredCtorIndex(ctor));
}

bool IsEmittedConstructor(clang::CXXConstructorDecl *ctor) {
  return IsEmittableMethod(ctor) && IsConvertedConstructor(ctor) &&
         !IsDerivedCopyOrMove(ctor) && ctor->isDefined();
}

unsigned GetDeclaredCtorIndex(const clang::CXXConstructorDecl *ctor) {
  const clang::Decl *target = ctor->getCanonicalDecl();
  if (auto *tmpl = ctor->getPrimaryTemplate()) {
    target = tmpl->getCanonicalDecl();
  }
  unsigned declared = 0;
  for (auto *decl : ctor->getParent()->decls()) {
    if (decl->isImplicit()) {
      continue;
    }
    auto *templated = decl;
    if (auto *tmpl = clang::dyn_cast<clang::FunctionTemplateDecl>(decl)) {
      templated = tmpl->getTemplatedDecl();
    }
    if (!clang::isa<clang::CXXConstructorDecl>(templated)) {
      continue;
    }
    ++declared;
    if (decl->getCanonicalDecl() == target) {
      return declared;
    }
  }
  if (ctor->isDefaultConstructor()) {
    return declared + 1;
  }
  return declared + (ctor->isCopyConstructor() ? 2 : 3);
}

clang::CXXConstructorDecl *
GetUserDefinedDefaultConstructor(const clang::CXXRecordDecl *decl) {
  for (auto c : decl->ctors()) {
    if (c->isUserProvided() && c->isDefaultConstructor() && c->hasBody() &&
        std::ranges::all_of(c->parameters(), HasUsableDefaultArg)) {
      return c;
    }
  }
  return nullptr;
}

clang::CXXConstructorDecl *
GetConvertedDefaultConstructor(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx || cxx->isUnion()) {
    return nullptr;
  }
  if (auto *ctor = GetUserDefinedDefaultConstructor(cxx)) {
    return ctor;
  }
  for (auto *ctor : cxx->ctors()) {
    if (IsConvertibleDefaultConstructor(ctor)) {
      return ctor;
    }
  }
  return nullptr;
}

bool HasUsableDefaultArg(const clang::ParmVarDecl *param) {
  return param->hasDefaultArg() && !param->hasUninstantiatedDefaultArg();
}

std::string GetFileName(const clang::Decl *decl) {
  const auto &ctx = decl->getASTContext();
  const auto full_location = ctx.getFullLoc(decl->getBeginLoc());
  const auto file_name = ctx.getSourceManager().getFilename(full_location);
  const std::filesystem::path file_path(file_name.begin(), file_name.end());
  return std::filesystem::exists(file_path)
             ? std::filesystem::canonical(file_path).string()
             : file_path.string();
}

unsigned GetLineNumber(const clang::Decl *decl) {
  const auto &ctx = decl->getASTContext();
  const auto &src_mgr = ctx.getSourceManager();
  const auto loc = decl->getLocation();
  return src_mgr.getPresumedLineNumber(loc);
}

unsigned GetColumnNumber(const clang::Decl *decl) {
  const auto &ctx = decl->getASTContext();
  const auto &src_mgr = ctx.getSourceManager();
  const auto loc = decl->getLocation();
  return src_mgr.getPresumedColumnNumber(loc);
}

unsigned GetArraySize(clang::QualType array_type) {
  assert(array_type->isArrayType());
  auto constant_array_ty = clang::dyn_cast<clang::ConstantArrayType>(
      array_type->getAsArrayTypeUnsafe());
  assert(constant_array_ty);
  return constant_array_ty->getSize().getZExtValue();
}

static std::string GetLocationID(const clang::Decl *decl) {
  auto id = std::format("{}:{}:{}", GetFileName(decl), GetLineNumber(decl),
                        GetColumnNumber(decl));
  if (auto loc = decl->getLocation(); loc.isMacroID()) {
    const auto &src_mgr = decl->getASTContext().getSourceManager();
    id += std::format(":{}:{}", src_mgr.getSpellingLineNumber(loc),
                      src_mgr.getSpellingColumnNumber(loc));
  }
  return id;
}

static std::string GetParamSignature(const clang::Decl *decl) {
  std::string args;
  if (auto fdecl = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    for (unsigned i = 0; i < fdecl->getNumParams(); ++i) {
      args += fdecl->getParamDecl(i)->getType().getAsString();
    }
    if (const auto *targs = fdecl->getTemplateSpecializationArgs()) {
      llvm::raw_string_ostream os(args);
      clang::printTemplateArgumentList(
          os, targs->asArray(), fdecl->getASTContext().getPrintingPolicy());
    }
  }
  return args;
}

static clang::MangleContext *mangle_context = nullptr;

void SetMangleContext(clang::MangleContext *context) {
  mangle_context = context;
}

clang::MangleContext *GetMangleContext() { return mangle_context; }

static std::string GetMangledName(const clang::Decl *decl) {
  assert(mangle_context);
  auto *named = clang::cast<clang::NamedDecl>(decl);
  if (!mangle_context->shouldMangleDeclName(named)) {
    return named->getNameAsString();
  }
  clang::GlobalDecl global;
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(decl)) {
    global = clang::GlobalDecl(ctor, clang::Ctor_Complete);
  } else if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(decl)) {
    global = clang::GlobalDecl(dtor, clang::Dtor_Complete);
  } else {
    global = clang::GlobalDecl(named);
  }
  std::string name;
  llvm::raw_string_ostream os(name);
  mangle_context->mangleName(global, os);
  return name;
}

static std::string
GetMangledTypeName(const clang::ClassTemplateSpecializationDecl *decl) {
  assert(mangle_context);
  std::string name;
  llvm::raw_string_ostream os(name);
  mangle_context->mangleCanonicalTypeName(
      decl->getASTContext().getCanonicalTagType(decl), os);
  return name;
}

static std::string GetLexicalSpecializationID(const clang::Decl *decl) {
  std::string id;
  if (const auto *var =
          clang::dyn_cast<clang::VarTemplateSpecializationDecl>(decl)) {
    id += GetMangledName(var);
  }
  if (const auto *fn = clang::dyn_cast<clang::FunctionDecl>(decl);
      fn && fn->getTemplateSpecializationArgs()) {
    id += GetMangledName(fn);
  }
  if (const auto *self =
          clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl)) {
    id += GetMangledTypeName(self);
  }
  if (const auto *spec =
          clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(
              decl->getLexicalDeclContext());
      spec && decl->getLexicalDeclContext() != decl->getDeclContext()) {
    id += GetMangledTypeName(spec);
  }
  for (const auto *dc = decl->getDeclContext(); dc; dc = dc->getParent()) {
    if (const auto *spec =
            clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(dc)) {
      id += GetMangledTypeName(spec);
    }
    if (const auto *fn = clang::dyn_cast<clang::FunctionDecl>(dc);
        fn && fn->getTemplateSpecializationArgs()) {
      id += GetMangledName(fn);
    }
  }
  return id;
}

std::string GetID(const clang::Decl *decl) {
  assert(decl);
  return GetLexicalSpecializationID(decl) + GetLocationID(decl) +
         GetParamSignature(decl);
}

std::string GetMethodID(const clang::CXXMethodDecl *decl) {
  return decl->getQualifiedNameAsString() + GetID(decl);
}

clang::QualType GetTypeForDecl(clang::ASTContext &ctx,
                               const clang::NamedDecl *decl) {
  if (const auto *spec =
          llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl)) {
    llvm::ArrayRef<clang::TemplateArgument> args =
        spec->getTemplateArgs().asArray();
    llvm::SmallVector<clang::TemplateArgument, 4> canon(args.begin(),
                                                        args.end());
    ctx.canonicalizeTemplateArguments(canon);

    return ctx.getTemplateSpecializationType(
        clang::ElaboratedTypeKeyword::None,
        clang::TemplateName(spec->getSpecializedTemplate()), args, canon);
  }

  const auto *rdecl = llvm::dyn_cast<clang::TagDecl>(decl);
  assert(rdecl && "Unsupported decl type");

  return ctx.getTagType(clang::ElaboratedTypeKeyword::None,
                        rdecl->getQualifier(), rdecl, /*OwnsTag*/ false);
}

bool HasFunctionParameterPack(const clang::FunctionDecl *decl) {
  if (auto *primary = decl->getPrimaryTemplate()) {
    decl = primary->getTemplatedDecl();
  }
  return decl->getNumParams() && decl->parameters().back()->isParameterPack();
}

std::string DisambiguateAnonymousTag(const clang::TagDecl *tag) {
  if (!tag) {
    return "";
  }
  // C++ does not allow collision between tags and typedef identifiers.
  if (tag->getASTContext().getLangOpts().CPlusPlus) {
    return "";
  }
  // Tag has an identifier, nothing to disambiguate.
  if (tag->getIdentifier()) {
    return "";
  }
  // The anonymous decl is named through a typedef; guards getName() below.
  auto typedef_decl = tag->getTypedefNameForAnonDecl();
  if (!typedef_decl || !typedef_decl->getDeclName().isIdentifier()) {
    return "";
  }
  // Only disambiguate user-defined types.
  if (tag->getASTContext().getSourceManager().isInSystemHeader(
          tag->getLocation())) {
    return "";
  }
  return typedef_decl->getName().str() + '_' + tag->getKindName().str();
}

// A number that is unique to key.
static size_t GetUniqueNumber(std::string key) {
  static std::unordered_map<std::string, size_t> numbers;
  return numbers.try_emplace(std::move(key), numbers.size()).first->second;
}

static size_t GetDeclId(const clang::NamedDecl *decl, bool internal) {
  std::string key = GetMangledName(decl) + GetParamSignature(decl);
  if (internal) {
    key += GetLocationID(decl);
  }
  return GetUniqueNumber(std::move(key));
}

void EscapeRustKeyword(std::string &name) {
  if (!name.empty() &&
      std::ranges::all_of(name, [](char c) { return c == '_'; })) {
    name += '_';
  }
  for (auto &keyword : rust_keywords) {
    if (!name.starts_with(keyword))
      continue;

    auto suffix = std::string_view(name).substr(strlen(keyword));
    if (std::ranges::all_of(suffix, [](char c) { return c == '_'; })) {
      name += '_';
      break;
    }
  }
}

std::string GetNamedDeclAsString(const clang::NamedDecl *decl) {
  auto name = decl->getDeclName().isIdentifier() ? decl->getName().str()
                                                 : decl->getNameAsString();
  if (auto *fn = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    name = GetFunctionBaseName(fn);
  }

  if (auto field = clang::dyn_cast<clang::FieldDecl>(decl)) {
    if (auto capture = AsLambdaCapture(field)) {
      return capture->capturesThis()
                 ? "this_"
                 : GetNamedDeclAsString(capture->getCapturedVar());
    }
  }

  auto *anonymous_record_var = clang::dyn_cast<clang::VarDecl>(decl);
  if (anonymous_record_var) {
    auto *record = anonymous_record_var->getType()->getAsRecordDecl();
    if (clang::isa<clang::ParmVarDecl>(decl) || !record ||
        record->getIdentifier()) {
      anonymous_record_var = nullptr;
    }
  }

  if (clang::isa<clang::DecompositionDecl>(decl)) {
    return std::format("__decomp_{}", GetUniqueNumber(GetID(decl)));
  }

  // Anonymous record or enum
  if (name.empty() &&
      (clang::isa<clang::RecordDecl>(decl) ||
       clang::isa<clang::FieldDecl>(decl) || anonymous_record_var ||
       clang::isa<clang::EnumDecl>(decl))) {
    const clang::NamedDecl *target = decl;
    if (clang::isa<clang::FieldDecl, clang::VarDecl>(decl)) {
      auto type = clang::cast<clang::ValueDecl>(decl)->getType();
      if (auto *record = type->getAsRecordDecl();
          record && !record->getIdentifier()) {
        target = record;
      }
    }
    auto *record = clang::dyn_cast<clang::CXXRecordDecl>(target);
    return std::format("{}_{}",
                       record && record->isLambda() ? "lambda" : "anon",
                       GetUniqueNumber(GetID(target)));
  }

  std::optional<size_t> id;
  if (auto *fn = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    if (!clang::isa<clang::CXXMethodDecl>(fn)) {
      id = GetDeclId(decl, fn->getFormalLinkage() == clang::Linkage::Internal);
    }
  } else if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
             var && IsGlobalVar(var)) {
    id = GetDeclId(var->getCanonicalDecl(),
                   var->getFormalLinkage() != clang::Linkage::External);
  } else if (auto *tag = clang::dyn_cast<clang::TagDecl>(decl);
             tag && (tag->getDeclContext()->isFunctionOrMethod() ||
                     tag->isInAnonymousNamespace())) {
    id = GetUniqueNumber(GetID(tag->getCanonicalDecl()));
  }
  if (id) {
    name += '_';
    name += std::to_string(*id);
  }

  EscapeRustKeyword(name);

  if (name.empty()) {
    auto *pdecl = llvm::dyn_cast<clang::ParmVarDecl>(decl);
    if (!pdecl) {
      decl->dump();
      llvm::report_fatal_error("Unexpected unnamed construct");
    }

    if (pdecl->isExplicitObjectParameter()) {
      name = "self";
    } else {
      name = std::format("_a{}", pdecl->getFunctionScopeIndex());
    }
  } else if (auto *pdecl = llvm::dyn_cast<clang::ParmVarDecl>(decl)) {
    // Expanded parameter packs share one name across the expansion
    if (auto *fn = llvm::dyn_cast_or_null<clang::FunctionDecl>(
            pdecl->getDeclContext());
        fn && llvm::count_if(fn->parameters(), [&](const auto *p) {
                return p->getName() == pdecl->getName();
              }) > 1) {
      name += '_';
      name += std::to_string(pdecl->getFunctionScopeIndex());
    }
  } else if (auto *var = llvm::dyn_cast<clang::VarDecl>(decl);
             var && var->isInitCapture()) {
    auto lambda =
        llvm::cast<clang::CXXMethodDecl>(var->getDeclContext())->getParent();
    if (llvm::count_if(lambda->captures(), [&](const clang::LambdaCapture &c) {
          return c.capturesVariable() &&
                 c.getCapturedVar()->getName() == var->getName();
        }) > 1) {
      auto captures = lambda->captures();
      auto it = llvm::find_if(captures, [&](const clang::LambdaCapture &c) {
        return c.capturesVariable() && c.getCapturedVar() == var;
      });
      assert(it != captures.end());
      name += '_';
      name += std::to_string(it - captures.begin());
    }
  }

  return name;
}

const char *AccessSpecifierAsString(clang::AccessSpecifier spec) {
  switch (spec) {
  case clang::AS_public:
  case clang::AS_none:
    return keyword::kPub;
  case clang::AS_protected:
  case clang::AS_private:
    return "";
  }
  std::unreachable();
}

clang::QualType GetReturnTypeOfFunction(const clang::CallExpr *expr) {
  if (auto *decl = expr->getCalleeDecl()) {
    if (auto *fn = decl->getAsFunction()) {
      return fn->getReturnType();
    }
  }

  auto callee_ty = expr->getCallee()->getType();
  if (auto *ptr_ty = callee_ty->getAs<clang::PointerType>()) {
    if (auto *fn_ty =
            ptr_ty->getPointeeType()->getAs<clang::FunctionProtoType>()) {
      return fn_ty->getReturnType();
    }
  }

  assert(0 && "Unhandled function prototype");
  return {};
}

const char *GetOverloadedOperator(const clang::FunctionDecl *decl) {
  auto *method = clang::dyn_cast<clang::CXXMethodDecl>(decl);
  unsigned operands =
      decl->getNumParams() + (method && !method->isStatic() ? 1 : 0);
  switch (decl->getOverloadedOperator()) {
  case clang::OO_PlusPlus:
    return operands == 2 ? "operator_post_inc" : "operator_inc";
  case clang::OO_MinusMinus:
    return operands == 2 ? "operator_post_dec" : "operator_dec";
  case clang::OO_Minus:
    return operands == 1 ? "operator_neg" : "operator_sub";
  case clang::OO_Plus:
    return operands == 1 ? "operator_pos" : "operator_add";
  case clang::OO_Star:
    return operands == 1 ? "operator_deref" : "operator_mul";
  case clang::OO_Amp:
    return operands == 1 ? "operator_addr" : "operator_bitand";
  case clang::OO_Less:
    return "operator_lt";
  case clang::OO_Greater:
    return "operator_gt";
  case clang::OO_LessEqual:
    return "operator_le";
  case clang::OO_GreaterEqual:
    return "operator_ge";
  case clang::OO_EqualEqual:
    return "operator_eq";
  case clang::OO_ExclaimEqual:
    return "operator_ne";
  case clang::OO_Spaceship:
    return "operator_cmp";
  case clang::OO_Slash:
    return "operator_div";
  case clang::OO_Percent:
    return "operator_rem";
  case clang::OO_Caret:
    return "operator_bitxor";
  case clang::OO_Pipe:
    return "operator_bitor";
  case clang::OO_Tilde:
    return "operator_bitnot";
  case clang::OO_Exclaim:
    return "operator_not";
  case clang::OO_Equal:
    return "operator_assign";
  case clang::OO_PlusEqual:
    return "operator_add_assign";
  case clang::OO_MinusEqual:
    return "operator_sub_assign";
  case clang::OO_StarEqual:
    return "operator_mul_assign";
  case clang::OO_SlashEqual:
    return "operator_div_assign";
  case clang::OO_PercentEqual:
    return "operator_rem_assign";
  case clang::OO_CaretEqual:
    return "operator_bitxor_assign";
  case clang::OO_AmpEqual:
    return "operator_bitand_assign";
  case clang::OO_PipeEqual:
    return "operator_bitor_assign";
  case clang::OO_LessLess:
    return "operator_shl";
  case clang::OO_GreaterGreater:
    return "operator_shr";
  case clang::OO_LessLessEqual:
    return "operator_shl_assign";
  case clang::OO_GreaterGreaterEqual:
    return "operator_shr_assign";
  case clang::OO_AmpAmp:
    return "operator_and";
  case clang::OO_PipePipe:
    return "operator_or";
  case clang::OO_Comma:
    return "operator_comma";
  case clang::OO_Arrow:
    return "operator_arrow";
  case clang::OO_Call:
    return "operator_call";
  case clang::OO_Subscript:
    return "operator_index";
  case clang::OO_New:
    return "operator_new";
  case clang::OO_Delete:
    return "operator_delete";
  case clang::OO_Array_New:
    return "operator_new_arr";
  case clang::OO_Array_Delete:
    return "operator_delete_arr";
  default:
    assert(0 && "unsupported overloaded operator");
    return "";
  }
}

bool IsImplicitAssignmentCall(const clang::CallExpr *expr) {
  const auto *call = clang::dyn_cast<clang::CXXMemberCallExpr>(expr);
  if (!call) {
    return false;
  }
  const auto *method = call->getMethodDecl();
  if (!method || !(method->isCopyAssignmentOperator() ||
                   method->isMoveAssignmentOperator())) {
    return false;
  }
  if (method->isUserProvided() && IsUserDefinedDecl(method)) {
    return false;
  }
  return !IsConvertibleImplicitMember(method);
}

const clang::CXXRecordDecl *AsLambdaClass(clang::QualType type) {
  auto decl = type->getAsCXXRecordDecl();
  return decl && decl->isLambda() ? decl : nullptr;
}

const clang::CXXMethodDecl *
AsLambdaOperatorCall(const clang::FunctionDecl *fn) {
  auto method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(fn);
  if (!method || !method->getParent()->isLambda() ||
      method->getOverloadedOperator() != clang::OO_Call) {
    return nullptr;
  }
  return method;
}

void ForEachLambdaCallOperator(
    const clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXMethodDecl *)> fn) {
  if (!decl->isGenericLambda()) {
    fn(decl->getLambdaCallOperator());
    return;
  }
  for (auto spec : decl->getDependentLambdaCallOperator()->specializations()) {
    if (spec->hasBody()) {
      fn(clang::cast<clang::CXXMethodDecl>(spec));
    }
  }
}

clang::CXXMethodDecl *
AsLambdaCallOperator(const clang::CXXConversionDecl *conversion) {
  auto decl = conversion->getParent();
  if (!decl->isGenericLambda()) {
    return decl->getLambdaCallOperator();
  }
  auto args = conversion->getTemplateSpecializationArgs()->asArray();
  clang::CXXMethodDecl *found = nullptr;
  ForEachLambdaCallOperator(decl, [&](clang::CXXMethodDecl *op) {
    auto op_args = op->getTemplateSpecializationArgs()->asArray();
    if (llvm::equal(args, op_args,
                    [](const clang::TemplateArgument &a,
                       const clang::TemplateArgument &b) {
                      return a.structurallyEquals(b);
                    })) {
      found = op;
    }
  });
  if (!found) {
    llvm::report_fatal_error("no call operator matches the lambda conversion");
  }
  return found;
}

unsigned
GetLambdaSpecializationIndex(const clang::FunctionDecl *call_operator) {
  std::optional<unsigned> index;
  unsigned i = 0;
  ForEachLambdaCallOperator(
      clang::cast<clang::CXXMethodDecl>(call_operator)->getParent(),
      [&](const clang::CXXMethodDecl *op) {
        if (op->getCanonicalDecl() == call_operator->getCanonicalDecl()) {
          index = i;
        }
        ++i;
      });
  assert(index);
  return *index;
}

const clang::LambdaCapture *AsLambdaCapture(const clang::FieldDecl *field) {
  auto decl = clang::dyn_cast<clang::CXXRecordDecl>(field->getParent());
  if (!decl || !decl->isLambda()) {
    return nullptr;
  }
  return decl->captures_begin() + field->getFieldIndex();
}

bool IsLambdaCopyOrMoveConstructor(const clang::CXXConstructorDecl *ctor) {
  auto decl = ctor->getParent();
  return ctor->isCopyOrMoveConstructor() && decl->isLambda();
}

bool LambdaNeedsDestruction(const clang::CXXRecordDecl *decl) {
  return llvm::any_of(decl->fields(), [](const clang::FieldDecl *field) {
    if (auto lambda = AsLambdaClass(field->getType())) {
      return LambdaNeedsDestruction(lambda);
    }
    return TypeNeedsDestruction(field->getType());
  });
}

clang::Expr *AsLambdaUncapturedConstant(const clang::FunctionDecl *fn,
                                        clang::DeclRefExpr *expr) {
  if (!AsLambdaOperatorCall(fn)) {
    return nullptr;
  }
  if (expr->isNonOdrUse() != clang::NOUR_Constant) {
    return nullptr;
  }
  auto var = clang::dyn_cast<clang::VarDecl>(expr->getDecl());
  if (!var || !var->hasLocalStorage()) {
    return nullptr;
  }
  if (var->getDeclContext() == fn) {
    return nullptr;
  }
  return var->getInit();
}

static const clang::FieldDecl *
AsLambdaCaptureField(const clang::FunctionDecl *fn, const clang::Expr *expr) {
  auto call = AsLambdaOperatorCall(fn);
  auto ref = clang::dyn_cast<clang::DeclRefExpr>(expr);
  if (!call || !ref || !ref->refersToEnclosingVariableOrCapture() ||
      ref->isNonOdrUse() != clang::NOUR_None) {
    return nullptr;
  }
  llvm::DenseMap<const clang::ValueDecl *, clang::FieldDecl *> fields;
  clang::FieldDecl *this_field = nullptr;
  call->getParent()->getCaptureFields(fields, this_field);
  auto field = fields.lookup(ref->getDecl());
  assert(field && "captured variable without a capture field");
  return field;
}

const clang::FieldDecl *AsLambdaCaptureThis(const clang::FunctionDecl *fn) {
  auto call = AsLambdaOperatorCall(fn);
  if (!call) {
    return nullptr;
  }
  for (auto field : call->getParent()->fields()) {
    if (AsLambdaCapture(field)->capturesThis()) {
      return field;
    }
  }
  return nullptr;
}

clang::QualType GetPassedParamType(const clang::ASTContext &ctx,
                                   clang::QualType type) {
  return UsesReturnSlot(type) ? ctx.getLValueReferenceType(type) : type;
}

static bool IsRangeForImplicitVar(const clang::VarDecl *var) {
  if (var->isCXXForRangeImplicitVar()) {
    return true;
  }
  auto &ctx = var->getASTContext();
  for (const auto &parent : ctx.getParents(*var)) {
    auto *decl_stmt = parent.get<clang::DeclStmt>();
    if (!decl_stmt) {
      continue;
    }
    for (const auto &grandparent : ctx.getParents(*decl_stmt)) {
      if (auto *range_for = grandparent.get<clang::CXXForRangeStmt>()) {
        return range_for->getRangeStmt() == decl_stmt ||
               range_for->getBeginStmt() == decl_stmt ||
               range_for->getEndStmt() == decl_stmt;
      }
    }
  }
  return false;
}

clang::QualType GetConvertedVarType(const clang::ValueDecl *decl) {
  if (clang::isa<clang::ParmVarDecl>(decl)) {
    return GetPassedParamType(decl->getASTContext(), decl->getType());
  }
  if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
      var && IsRangeForImplicitVar(var) && !var->getType()->isReferenceType()) {
    return decl->getASTContext().getLValueReferenceType(var->getType());
  }
  return decl->getType();
}

clang::QualType GetDeclRefType(const clang::FunctionDecl *fn,
                               const clang::Expr *expr,
                               const clang::ValueDecl *decl) {
  auto field = AsLambdaCaptureField(fn, expr);
  return field ? field->getType() : GetConvertedVarType(decl);
}

bool IsUserOperatorCall(const clang::CXXOperatorCallExpr *expr) {
  const auto *callee = expr->getDirectCallee();
  if (!callee || AsLambdaOperatorCall(callee)) {
    return false;
  }
  if (callee->isDefaulted() && IsComparisonOperator(callee)) {
    const clang::Decl *owner = callee;
    if (const auto *method = clang::dyn_cast<clang::CXXMethodDecl>(callee)) {
      owner = method->getParent();
    }
    return IsUserDefinedDecl(owner);
  }
  if (const auto *method = clang::dyn_cast<clang::CXXMethodDecl>(callee);
      method && IsConvertibleImplicitMember(method)) {
    return true;
  }
  if (!callee->isUserProvided() || !IsUserDefinedDecl(callee)) {
    return false;
  }
  if (const auto *method = clang::dyn_cast<clang::CXXMethodDecl>(callee)) {
    return !method->getParent()->isLambda();
  }
  return true;
}

std::string GetFunctionBaseName(const clang::FunctionDecl *decl) {
  if (auto *conversion = clang::dyn_cast<clang::CXXConversionDecl>(decl)) {
    auto name = "operator_" + conversion->getConversionType().getAsString();
    std::replace_if(
        name.begin(), name.end(), [](char c) { return !std::isalnum(c); }, '_');
    return name;
  }
  if (decl->isOverloadedOperator()) {
    return GetOverloadedOperator(decl);
  }
  if (auto *suffix = decl->getLiteralIdentifier()) {
    return "operator_literal_" + suffix->getName().str();
  }
  return decl->getNameAsString();
}

void ToIdentifier(std::string &name) {
  ReplaceAll(name, "[", "arr");
  ReplaceAll(name, "]", "arr");
  ReplaceAll(name, ";", "_");
  ReplaceAll(name, ",", "_");
  name.erase(std::remove_if(name.begin(), name.end(),
                            [](char c) {
                              return c == '<' || c == '>' || c == ' ' ||
                                     c == ':' || c == '(' || c == ')' ||
                                     c == '-';
                            }),
             name.end());
  std::replace(name.begin(), name.end(), '*', 'p');
}

bool HasMethodNamed(const clang::CXXRecordDecl *record, llvm::StringRef name) {
  return llvm::any_of(record->methods(),
                      [&](const clang::CXXMethodDecl *method) {
                        return method->getDeclName().isIdentifier() &&
                               method->getName() == name;
                      });
}

clang::CXXDestructorDecl *
GetUserDefinedDestructor(const clang::CXXRecordDecl *decl) {
  if (!decl->hasDefinition() || !IsUserDefinedDecl(decl) ||
      !decl->hasUserDeclaredDestructor()) {
    return nullptr;
  }
  // The destructor may be defined in another translation unit, and so may be
  // defaulted there.
  auto *dtor = decl->getDestructor();
  return dtor && dtor->isUserProvided() ? dtor : nullptr;
}

bool IsConvertedDestructor(const clang::CXXDestructorDecl *dtor) {
  auto *user = GetUserDefinedDestructor(dtor->getParent());
  return user && user->getCanonicalDecl() == dtor->getCanonicalDecl();
}

const clang::CXXMethodDecl *
GetWrappedCopyAssignment(const clang::CXXRecordDecl *decl) {
  for (auto *method : decl->methods()) {
    if (method->isCopyAssignmentOperator() && IsUserWrittenMember(method) &&
        !method->isDeleted() && !method->isVirtual() &&
        !GetRecordTrait(method) &&
        (!method->getParamDecl(0)->getType()->isReferenceType() ||
         !method->getReturnType()->isLValueReferenceType())) {
      return method;
    }
  }
  return nullptr;
}

bool WrapsMoveAssignment(const clang::CXXRecordDecl *decl) {
  return GetWrappedCopyAssignment(decl) &&
         !decl->hasUserDeclaredMoveAssignment();
}

bool ImplementsRecordTrait(const clang::RecordDecl *decl,
                           const RecordTrait &trait) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  if (!cxx) {
    return false;
  }
  if ((&trait == &kCopyAssignable && GetWrappedCopyAssignment(cxx)) ||
      (&trait == &kMoveAssignable && WrapsMoveAssignment(cxx))) {
    return true;
  }
  return llvm::any_of(cxx->methods(), [&](auto *method) {
    return GetRecordTrait(method) == &trait;
  });
}

bool TypeNeedsDestruction(clang::QualType type) {
  if (type->isArrayType()) {
    type = clang::QualType(type->getBaseElementTypeUnsafe(), 0);
  }
  auto *record = type->getAsCXXRecordDecl();
  if (!record || !record->hasDefinition()) {
    return false;
  }
  if (!IsUserDefinedDecl(record)) {
    return !record->hasTrivialDestructor();
  }
  return GetUserDefinedDestructor(record) ||
         llvm::any_of(record->fields(), [](const clang::FieldDecl *field) {
           return TypeNeedsDestruction(field->getType());
         });
}

std::vector<const clang::FieldDecl *>
FieldsToDestroy(const clang::CXXRecordDecl *decl) {
  std::vector<const clang::FieldDecl *> fields;
  for (auto *field : decl->fields()) {
    if (TypeNeedsDestruction(field->getType())) {
      fields.push_back(field);
    }
  }
  std::ranges::reverse(fields);
  return fields;
}

llvm::ArrayRef<clang::ParmVarDecl *>
DefinitionParameters(const clang::FunctionDecl *decl) {
  if (auto *definition = decl->getDefinition()) {
    return definition->parameters();
  }
  return decl->parameters();
}

bool IsComparisonOperator(const clang::FunctionDecl *fn) {
  switch (fn->getOverloadedOperator()) {
  case clang::OO_EqualEqual:
  case clang::OO_ExclaimEqual:
  case clang::OO_Less:
  case clang::OO_LessEqual:
  case clang::OO_Greater:
  case clang::OO_GreaterEqual:
  case clang::OO_Spaceship:
    return true;
  default:
    return false;
  }
}

namespace {
class TranslationUnitScope {
public:
  explicit TranslationUnitScope(clang::Sema &sema)
      : sema_(sema),
        scope_(nullptr, clang::Scope::DeclScope, sema.getDiagnostics()) {
    scope_.setEntity(sema.Context.getTranslationUnitDecl());
    saved_ = std::exchange(sema.TUScope, &scope_);
  }

  ~TranslationUnitScope() { sema_.TUScope = saved_; }

  TranslationUnitScope(const TranslationUnitScope &) = delete;

  TranslationUnitScope &operator=(const TranslationUnitScope &) = delete;

  clang::Scope *get() { return &scope_; }

private:
  clang::Sema &sema_;
  clang::Scope scope_;
  clang::Scope *saved_;
};
} // namespace

static clang::ExprResult BuildOperatorExpr(clang::Sema &sema,
                                           clang::Scope *scope,
                                           const OperatorTrait &trait,
                                           clang::Expr *lhs, clang::Expr *rhs) {
  auto loc = lhs->getExprLoc();
  switch (trait.form) {
  case OperatorForm::kBinary:
    return sema.BuildBinOp(scope, loc,
                           static_cast<clang::BinaryOperatorKind>(trait.opcode),
                           lhs, rhs);
  case OperatorForm::kUnary:
    return sema.BuildUnaryOp(
        scope, loc, static_cast<clang::UnaryOperatorKind>(trait.opcode), lhs);
  case OperatorForm::kArrow:
    return sema.BuildOverloadedArrowExpr(scope, lhs, loc);
  case OperatorForm::kSubscript:
    return sema.ActOnArraySubscriptExpr(scope, lhs, loc, rhs, loc);
  }
  llvm_unreachable("unknown operator form");
}

static clang::Expr *BuildInTranslationUnit(
    clang::Sema &sema,
    llvm::function_ref<clang::ExprResult(clang::Scope *)> build) {
  TranslationUnitScope tu_scope(sema);
  RuleDecls::Trial trial(sema);
  clang::ExprResult result;
  {
    clang::Sema::GlobalEagerInstantiationScope instantiations(
        sema, /*Enabled=*/true, /*AtEndOfTU=*/false);
    result = build(tu_scope.get());
    instantiations.perform();
  }
  return result.isUsable() && !trial.failed() ? result.get() : nullptr;
}

static clang::Expr *BuildOperator(clang::Sema &sema, const OperatorTrait &trait,
                                  clang::Expr *lhs, clang::Expr *rhs,
                                  bool is_test) {
  auto *expr = BuildInTranslationUnit(sema, [&](clang::Scope *scope) {
    auto result = BuildOperatorExpr(sema, scope, trait, lhs, rhs);
    if (is_test && result.isUsable()) {
      result = sema.PerformContextuallyConvertToBool(result.get());
    }
    if (result.isUsable()) {
      result = sema.ActOnFinishFullExpr(result.get(), /*DiscardedValue=*/false);
    }
    return result;
  });
  if (!expr) {
    return nullptr;
  }
  auto *call =
      clang::dyn_cast<clang::CXXOperatorCallExpr>(expr->IgnoreImplicit());
  if (!trait.is_comparison && !call) {
    return nullptr;
  }
  if (auto *callee = call ? call->getDirectCallee() : nullptr;
      callee && !callee->isDefined() && !callee->isDefaulted()) {
    return nullptr;
  }
  if (trait.is_slot && expr->getType()->isVoidType()) {
    return nullptr;
  }
  return expr;
}

bool Operators::Has(const OperatorTrait &trait) const {
  auto expr = exprs.find(&trait);
  if (expr == exprs.end() || !expr->second) {
    return false;
  }
  if (!trait.has_test) {
    return true;
  }
  auto test = tests.find(&trait);
  return test != tests.end() && test->second;
}

static clang::OverloadedOperatorKind
GetOverloadedOperator(const OperatorTrait &trait) {
  switch (trait.form) {
  case OperatorForm::kBinary:
    return clang::BinaryOperator::getOverloadedOperator(
        static_cast<clang::BinaryOperatorKind>(trait.opcode));
  case OperatorForm::kUnary:
    return clang::UnaryOperator::getOverloadedOperator(
        static_cast<clang::UnaryOperatorKind>(trait.opcode));
  case OperatorForm::kArrow:
    return clang::OO_Arrow;
  case OperatorForm::kSubscript:
    return clang::OO_Subscript;
  }
  llvm_unreachable("unknown operator form");
}

static std::vector<const clang::FunctionDecl *>
GetOperatorDecls(clang::ASTContext &ctx, clang::QualType lhs,
                 clang::QualType rhs, clang::OverloadedOperatorKind kind) {
  std::vector<const clang::FunctionDecl *> decls;
  auto add = [&](const clang::NamedDecl *found) {
    auto *fn = clang::dyn_cast_or_null<clang::FunctionDecl>(found);
    if (!fn || fn->getOverloadedOperator() != kind || fn->isDeleted() ||
        fn->isTemplated()) {
      return;
    }
    fn = fn->getCanonicalDecl();
    if (!llvm::is_contained(decls, fn)) {
      decls.push_back(fn);
    }
  };
  auto name = ctx.DeclarationNames.getCXXOperatorName(kind);
  for (auto type : {lhs, rhs}) {
    auto *record = type->getAsCXXRecordDecl();
    if (!record || !record->hasDefinition()) {
      continue;
    }
    record = record->getDefinition();
    if (type == lhs) {
      for (auto *found : record->lookup(name)) {
        add(found);
      }
    }
    for (auto *friend_decl : record->friends()) {
      add(friend_decl->getFriendDecl());
    }
    for (auto *found : record->getEnclosingNamespaceContext()->lookup(name)) {
      add(found);
    }
  }
  return decls;
}

static std::vector<clang::QualType>
GetOperatorOperands(const clang::FunctionDecl *fn) {
  std::vector<clang::QualType> operands;
  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(fn);
      method && method->isImplicitObjectMemberFunction()) {
    operands.push_back(method->getFunctionObjectParameterReferenceType());
  }
  for (const auto *param : fn->parameters()) {
    operands.push_back(param->getType());
  }
  return operands;
}

static Operators BuildOperators(clang::Sema &sema, clang::BlockDecl *context,
                                clang::QualType lhs, clang::QualType rhs,
                                std::span<const OperatorTrait *const> traits) {
  auto &ctx = sema.getASTContext();
  auto loc = context->getCaretLocation();
  auto reference_operand = [&](llvm::StringRef name,
                               clang::QualType reference) {
    return clang::VarDecl::Create(
        ctx, context, loc, loc, &ctx.Idents.get(name), reference,
        ctx.getTrivialTypeSourceInfo(reference, loc), clang::SC_None);
  };
  auto operand = [&](llvm::StringRef name, clang::QualType type) {
    return reference_operand(name, ctx.getLValueReferenceType(type));
  };
  Operators operators{lhs,
                      rhs,
                      operand("__lhs", lhs.withConst()),
                      operand("__lhs", lhs),
                      operand("__rhs", rhs.withConst()),
                      {},
                      {}};
  auto refer = [&](clang::VarDecl *var) -> clang::Expr * {
    auto type = var->getType().getNonReferenceType();
    clang::Expr *ref = clang::DeclRefExpr::Create(ctx, {}, {}, var, false, loc,
                                                  type, clang::VK_LValue);
    if (!var->getType()->isRValueReferenceType()) {
      return ref;
    }
    return clang::ImplicitCastExpr::Create(ctx, type, clang::CK_NoOp, ref,
                                           nullptr, clang::VK_XValue,
                                           clang::FPOptionsOverride());
  };
  auto callee = [](const clang::Expr *expr) -> const clang::FunctionDecl * {
    auto *call = expr ? clang::dyn_cast<clang::CXXOperatorCallExpr>(
                            expr->IgnoreImplicit())
                      : nullptr;
    auto *fn = call ? call->getDirectCallee() : nullptr;
    return fn ? fn->getCanonicalDecl() : nullptr;
  };
  for (const auto *trait : traits) {
    auto *lhs_var = trait->is_mutable ? operators.mutable_lhs : operators.lhs;
    auto *result = BuildOperator(sema, *trait, refer(lhs_var),
                                 refer(operators.rhs), false);
    operators.exprs.emplace(trait, result);
    if (result && trait->has_test) {
      operators.tests.emplace(trait, BuildOperator(sema, *trait, refer(lhs_var),
                                                   refer(operators.rhs), true));
    }
  }
  auto bare = [](clang::QualType type) {
    return type.getNonReferenceType().getUnqualifiedType().getCanonicalType();
  };
  auto is_parameter_object = [&](clang::QualType type) {
    return !type->isReferenceType() && UsesReturnSlot(type);
  };
  auto as_reference = [&](clang::QualType type) {
    if (type->isReferenceType()) {
      return type.getCanonicalType();
    }
    return ctx.getLValueReferenceType(
        is_parameter_object(type) ? bare(type) : bare(type).withConst());
  };
  for (const auto *trait : traits) {
    if (trait == &kThreeWayComparable) {
      continue;
    }
    bool binary = trait->form == OperatorForm::kBinary ||
                  trait->form == OperatorForm::kSubscript;
    bool postfix = trait->form == OperatorForm::kUnary &&
                   (trait->opcode == clang::UO_PostInc ||
                    trait->opcode == clang::UO_PostDec);
    auto default_lhs =
        ctx.getLValueReferenceType(trait->is_mutable ? lhs : lhs.withConst());
    auto default_rhs = ctx.getLValueReferenceType(rhs.withConst());
    std::vector<std::tuple<clang::QualType, bool, clang::QualType, bool>> forms;
    for (const auto *fn :
         GetOperatorDecls(ctx, lhs, rhs, GetOverloadedOperator(*trait))) {
      auto operands = GetOperatorOperands(fn);
      if (operands.size() != (binary || postfix ? 2u : 1u) ||
          bare(operands[0]) != lhs || (binary && bare(operands[1]) != rhs)) {
        continue;
      }
      auto lhs_ref = as_reference(operands[0]);
      auto rhs_ref = binary ? as_reference(operands[1]) : default_rhs;
      bool lhs_parameter_object = is_parameter_object(operands[0]);
      bool rhs_parameter_object = binary && is_parameter_object(operands[1]);
      auto form = std::tuple(lhs_ref, lhs_parameter_object, rhs_ref,
                             rhs_parameter_object);
      if ((!lhs_parameter_object && !rhs_parameter_object &&
           ctx.hasSameType(lhs_ref, default_lhs) &&
           ctx.hasSameType(rhs_ref, default_rhs)) ||
          llvm::is_contained(forms, form)) {
        continue;
      }
      forms.push_back(form);
      auto *lhs_var = reference_operand("__lhs", lhs_ref);
      auto *rhs_var = reference_operand("__rhs", rhs_ref);
      auto *expr =
          BuildOperator(sema, *trait, refer(lhs_var), refer(rhs_var), false);
      auto *test = expr && trait->has_test
                       ? BuildOperator(sema, *trait, refer(lhs_var),
                                       refer(rhs_var), true)
                       : nullptr;
      if (callee(expr) != fn || (trait->has_test && !test)) {
        continue;
      }
      if (auto it = operators.exprs.find(trait);
          it != operators.exprs.end() && callee(it->second) == fn) {
        it->second = nullptr;
        operators.tests.erase(trait);
      }
      operators.declared.push_back({trait, lhs_var, binary ? rhs_var : nullptr,
                                    expr, test, lhs_parameter_object,
                                    rhs_parameter_object});
    }
  }
  return operators;
}

static std::vector<const OperatorTrait *> SelfOperatorTraits() {
  std::vector<const OperatorTrait *> traits(
      std::begin(kRelationalComparisonTraits),
      std::end(kRelationalComparisonTraits));
  traits.push_back(&kThreeWayComparable);
  for (const auto &trait : kUnaryOperatorTraits) {
    traits.push_back(&trait);
  }
  for (const auto &trait : kBinaryOperatorTraits) {
    traits.push_back(&trait);
  }
  return traits;
}

static std::vector<const OperatorTrait *> OtherOperatorTraits() {
  std::vector<const OperatorTrait *> traits(
      std::begin(kRelationalComparisonTraits),
      std::end(kRelationalComparisonTraits));
  for (const auto &trait : kBinaryOperatorTraits) {
    traits.push_back(&trait);
  }
  return traits;
}

const RecordOperators &GetRecordOperators(clang::Sema &sema,
                                          const clang::CXXRecordDecl *decl) {
  static std::unordered_map<const clang::CXXRecordDecl *, RecordOperators>
      built;
  static const auto self_traits = SelfOperatorTraits();
  static const auto other_traits = OtherOperatorTraits();
  decl = decl->getCanonicalDecl();
  if (auto it = built.find(decl); it != built.end()) {
    return it->second;
  }
  auto &ctx = sema.getASTContext();
  auto *context = clang::BlockDecl::Create(ctx, ctx.getTranslationUnitDecl(),
                                           decl->getLocation());
  clang::QualType self = ctx.getCanonicalTagType(decl);
  RecordOperators operators{
      BuildOperators(sema, context, self, self, self_traits), {}};
  for (auto other : GetOperatorOperandTypes(decl)) {
    operators.others.push_back(
        {other, BuildOperators(sema, context, self, other, other_traits),
         BuildOperators(sema, context, other, self, other_traits)});
  }
  return built.emplace(decl, std::move(operators)).first->second;
}

bool ModelsThreeWayComparable(clang::ASTContext &ctx,
                              const Operators &operators) {
  auto *three_way = operators.exprs.at(&kThreeWayComparable);
  return three_way && three_way->isPRValue() &&
         ctx.CompCategories.lookupInfoForType(three_way->getType()) &&
         llvm::all_of(
             kRelationalComparisonTraits,
             [&](const OperatorTrait *trait) { return operators.Has(*trait); });
}

void DefineImplicitMembers(clang::Sema &sema, clang::CXXRecordDecl *decl) {
  TranslationUnitScope tu_scope(sema);
  sema.ForceDeclarationOfImplicitMembers(decl);
  for (auto *field : decl->fields()) {
    if (field->hasInClassInitializer() && !field->getInClassInitializer()) {
      RuleDecls::Trial trial(sema);
      clang::Sema::GlobalEagerInstantiationScope instantiations(
          sema, /*Enabled=*/true, /*AtEndOfTU=*/false);
#if CLANG_VERSION_MAJOR >= 24
      sema.BuildCXXCtorDefaultInitExpr(decl->getLocation(), field);
#else
      sema.BuildCXXDefaultInitExpr(decl->getLocation(), field);
#endif
      instantiations.perform();
    }
  }
  auto define = [&](clang::FunctionDecl *fn, auto &&definer) {
    RuleDecls::Trial trial(sema);
    clang::DiagnosticErrorTrap errors(sema.getDiagnostics());
    {
      clang::Sema::GlobalEagerInstantiationScope instantiations(
          sema, /*Enabled=*/true, /*AtEndOfTU=*/false);
      definer();
      instantiations.perform();
    }
    if (trial.failed() || errors.hasErrorOccurred()) {
      fn->setDeletedAsWritten(true);
    }
  };
  for (auto ctor : decl->ctors()) {
    // The field initializers of the default constructor are translated.
    if (ctor->isDefaultConstructor() && !ctor->doesThisDeclarationHaveABody() &&
        IsConvertibleDefaultConstructor(ctor)) {
      define(ctor, [&] {
        sema.DefineImplicitDefaultConstructor(decl->getLocation(), ctor);
      });
    }
    if (ctor->isCopyConstructor() && ctor->isImplicit() &&
        !ctor->doesThisDeclarationHaveABody() && !ctor->isDeleted()) {
      define(ctor, [&] {
        sema.DefineImplicitCopyConstructor(decl->getLocation(), ctor);
      });
    }
    if (ctor->isMoveConstructor() && !ctor->isUserProvided() &&
        !ctor->doesThisDeclarationHaveABody() && !ctor->isDeleted() &&
        NeedsDefaultedMoveConstructor(decl) && !IsDerivedCopyOrMove(ctor)) {
      define(ctor, [&] {
        sema.DefineImplicitMoveConstructor(decl->getLocation(), ctor);
      });
    }
  }
  for (auto *method : decl->methods()) {
    if (method->isMoveAssignmentOperator() && !method->isUserProvided() &&
        !method->doesThisDeclarationHaveABody() && !method->isDeleted() &&
        NeedsDefaultedMoveAssignment(decl) && !IsDerivedCopyOrMove(method)) {
      define(method, [&] {
        sema.DefineImplicitMoveAssignment(decl->getLocation(), method);
      });
    }
    if (method->isCopyAssignmentOperator() && !method->isUserProvided() &&
        !method->doesThisDeclarationHaveABody() && !method->isDeleted() &&
        NeedsDefaultedCopyAssignment(decl)) {
      define(method, [&] {
        sema.DefineImplicitCopyAssignment(decl->getLocation(), method);
      });
    }
  }
  auto define_defaulted_comparison = [&](clang::FunctionDecl *fn) {
    if (!fn || !IsComparisonOperator(fn) || !fn->isDefaulted() ||
        fn->doesThisDeclarationHaveABody()) {
      return;
    }
#if CLANG_VERSION_MAJOR >= 24
    auto kind = fn->getDefaultedComparisonKind();
#else
    auto kind = sema.getDefaultedComparisonKind(fn);
#endif
    define(fn, [&] {
      sema.DefineDefaultedComparison(decl->getLocation(), fn, kind);
    });
  };
  for (auto *method : decl->methods()) {
    define_defaulted_comparison(method);
  }
  for (auto *friend_decl : decl->friends()) {
    define_defaulted_comparison(clang::dyn_cast_or_null<clang::FunctionDecl>(
        friend_decl->getFriendDecl()));
  }
}

bool IsEmittableMethod(clang::CXXMethodDecl *method) {
  if (method->isDeleted()) {
    return false;
  }
  if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(method)) {
    return IsConvertedDestructor(dtor) &&
           method->isThisDeclarationADefinition();
  }
  // Virtual methods go into the base trait impl
  if (method->isVirtual()) {
    return false;
  }
  if (IsComparisonOperator(method)) {
    return method->hasBody();
  }
  if (IsConvertibleImplicitMember(method)) {
    return method->hasBody() || method->isUserProvided();
  }
  // Compiler-generated members are covered by derived traits, but
  // constructors defaulted out of line are translated from their definitions,
  // as other translation units can't know that they are defaulted.
  if (method->isImplicit()) {
    return false;
  }
  if (auto *definition = method->getDefinition();
      definition && definition->isDefaulted() &&
      !(method->isUserProvided() &&
        clang::isa<clang::CXXConstructorDecl>(method))) {
    return false;
  }
  return method->isThisDeclarationADefinition() ||
         clang::isa<clang::CXXConstructorDecl>(method);
}

bool IsMethodOnPtr(const clang::CXXMethodDecl *method) {
  if (method->isDeleted() || method->isStatic() || method->isVirtual() ||
      clang::isa<clang::CXXConstructorDecl>(method)) {
    return false;
  }
  if (IsConvertibleImplicitMember(method)) {
    return method->hasBody();
  }
  if (method->isImplicit() && !IsComparisonOperator(method)) {
    return false;
  }
  if (!IsUserDefinedDecl(method->getParent()) ||
      method->getParent()->isLambda()) {
    return false;
  }
  // Members defaulted out of line are translated from their definitions.
  if (auto *definition = method->getDefinition();
      definition && definition->isDefaulted() && !method->isUserProvided() &&
      !IsComparisonOperator(method)) {
    return false;
  }
  if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(method)) {
    return !dtor->isImplicit() && !dtor->isDefaulted();
  }
  return true;
}

// `c ? a : b` -> `c ? &a : &b`
clang::ConditionalOperator *
MakeConditionalAddrOf(clang::ASTContext &ctx,
                      clang::ConditionalOperator *expr) {
  auto addr_of = [&](clang::Expr *branch) {
    return clang::UnaryOperator::Create(
        ctx, branch, clang::UO_AddrOf, ctx.getPointerType(branch->getType()),
        clang::VK_PRValue, clang::OK_Ordinary, branch->getExprLoc(), false,
        clang::FPOptionsOverride());
  };
  return new (ctx) clang::ConditionalOperator(
      expr->getCond(), expr->getQuestionLoc(), addr_of(expr->getTrueExpr()),
      expr->getColonLoc(), addr_of(expr->getFalseExpr()),
      ctx.getPointerType(expr->getType()), clang::VK_PRValue,
      clang::OK_Ordinary);
}

clang::Expr *ToAddrOf(clang::ASTContext &ctx, clang::Expr *expr) {
  return clang::UnaryOperator::Create(
      ctx, expr, clang::UnaryOperatorKind::UO_AddrOf, expr->getType(),
      expr->getValueKind(), expr->getObjectKind(), expr->getExprLoc(), false,
      {});
}

clang::CXXConstructExpr *MakeConstructExpr(clang::ASTContext &ctx,
                                           clang::QualType type,
                                           clang::CXXConstructorDecl *ctor,
                                           llvm::ArrayRef<clang::Expr *> args) {
  return clang::CXXConstructExpr::Create(
      ctx, type, clang::SourceLocation(), ctor,
      /*Elidable=*/false, args,
      /*HadMultipleCandidates=*/false,
      /*ListInitialization=*/false,
      /*StdInitListInitialization=*/false,
      /*ZeroInitialization=*/false, clang::CXXConstructionKind::Complete,
      clang::SourceRange());
}

clang::CXXConstructExpr *
MakeDefaultConstructExpr(clang::ASTContext &ctx,
                         const clang::CXXRecordDecl *decl,
                         clang::CXXConstructorDecl *ctor) {
  std::vector<clang::Expr *> args;
  for (auto *param : ctor->parameters()) {
    args.push_back(clang::CXXDefaultArgExpr::Create(ctx, param->getLocation(),
                                                    param, nullptr, ctor));
  }
  return MakeConstructExpr(ctx, ctx.getCanonicalTagType(decl), ctor, args);
}

clang::CXXConstructExpr *GetArrayNewElementConstruct(clang::ASTContext &ctx,
                                                     clang::CXXNewExpr *expr) {
  auto *record = expr->getAllocatedType()->getAsCXXRecordDecl();
  auto *construct =
      clang::dyn_cast_or_null<clang::CXXConstructExpr>(expr->getInitializer());
  if (!record || !construct || construct->getConstructor()->isTrivial()) {
    return nullptr;
  }
  auto *element =
      MakeDefaultConstructExpr(ctx, record, construct->getConstructor());
  return BuildsInStorage(element) ? element : nullptr;
}

std::optional<clang::ArrayRef<clang::TemplateArgument>>
GetTemplateArgs(clang::QualType qual_type, clang::Expr *expr) {
  if (auto ty = clang::dyn_cast<clang::TemplateSpecializationType>(qual_type)) {
    return ty->template_arguments();
  }

  if (auto *decl = qual_type->getAsCXXRecordDecl()) {
    if (auto *tpldecl =
            clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(decl)) {
      return tpldecl->getTemplateArgs().asArray();
    }
  }

  if (!expr) {
    return std::nullopt;
  }

  if (auto *call = clang::dyn_cast<clang::CallExpr>(expr)) {
    expr = call->getCallee();
  }
  expr = expr->IgnoreCasts();

  switch (expr->getStmtClass()) {
  case clang::Stmt::MemberExprClass: {
    if (auto *member = clang::dyn_cast<clang::MemberExpr>(expr)) {
      if (auto *method =
              clang::dyn_cast<clang::CXXMethodDecl>(member->getMemberDecl())) {
        qual_type = method->getThisType();
      }
    }
    break;
  }
  case clang::Stmt::DeclRefExprClass: {
    if (auto *value_decl =
            clang::dyn_cast<clang::DeclRefExpr>(expr)->getDecl()) {
      if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(value_decl);
          method && method->isOverloadedOperator()) {
        qual_type = method->getThisType();
        break;
      } else if (auto *function = value_decl->getAsFunction()) {
        qual_type = function->getReturnType();
        break;
      }
    }
    break;
  }
  default:
    qual_type = expr->getType()->getCanonicalTypeInternal();
    break;
  }

  if (auto pt = qual_type->getPointeeType(); !pt.isNull())
    qual_type = pt;

  return GetTemplateArgs(qual_type);
}

clang::Expr *GetCallObject(clang::CallExpr *expr) {
  if (auto *member = clang::dyn_cast<clang::MemberExpr>(
          expr->getCallee()->IgnoreParenImpCasts())) {
    return member->getBase();
  }
  if (auto *opcall = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
    if (opcall->getNumArgs() > 0)
      return opcall->getArg(0)->IgnoreParenImpCasts();
  }
  return nullptr;
}

static void GetAllVarsImpl(const clang::Stmt *stmt,
                           std::unordered_set<const clang::ValueDecl *> &vars) {
  if (!stmt) {
    return;
  }

  if (auto *decl_ref = clang::dyn_cast<clang::DeclRefExpr>(stmt)) {
    if (!clang::isa<clang::EnumConstantDecl>(decl_ref->getDecl())) {
      vars.insert(decl_ref->getDecl());
    }
  } else if (auto *member = clang::dyn_cast<clang::MemberExpr>(stmt)) {
    vars.insert(member->getMemberDecl());
    GetAllVarsImpl(member->getBase(), vars);
  }

  for (auto *child : stmt->children()) {
    GetAllVarsImpl(child, vars);
  }
}

std::unordered_set<const clang::ValueDecl *>
GetAllVars(const clang::Stmt *stmt) {
  std::unordered_set<const clang::ValueDecl *> vars;
  GetAllVarsImpl(stmt, vars);
  return vars;
}

// Whether pred holds for stmt or for any statement in it.
static bool AnyStmt(const clang::Stmt *stmt,
                    llvm::function_ref<bool(const clang::Stmt *)> pred) {
  return stmt &&
         (pred(stmt) ||
          std::ranges::any_of(stmt->children(), [&](const clang::Stmt *child) {
            return AnyStmt(child, pred);
          }));
}

bool ReferencesVar(const clang::Stmt *stmt, const clang::VarDecl *var) {
  if (!stmt || clang::isa<clang::UnaryExprOrTypeTraitExpr>(stmt)) {
    return false;
  }
  if (auto *decl_ref = clang::dyn_cast<clang::DeclRefExpr>(stmt)) {
    return decl_ref->getDecl() == var;
  }
  return std::ranges::any_of(stmt->children(), [var](const clang::Stmt *child) {
    return ReferencesVar(child, var);
  });
}

bool ReferToCommonVar(const clang::Stmt *a, const clang::Stmt *b) {
  auto a_vars = GetAllVars(a);
  return std::ranges::any_of(GetAllVars(b), [&](const clang::ValueDecl *var) {
    return a_vars.contains(var);
  });
}

static bool IsPointerVar(const clang::ValueDecl *var) {
  return var->getType()->isPointerType() || var->getType()->isReferenceType();
}

bool RefersToPointer(const clang::Stmt *stmt) {
  return std::ranges::any_of(GetAllVars(stmt), IsPointerVar);
}

bool IsTriviallyDefaultConstructible(const clang::RecordDecl *decl) {
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  return !cxx || cxx->hasTrivialDefaultConstructor();
}

clang::Expr *GetFieldInitializer(const clang::CXXConstructorDecl *ctor,
                                 const clang::FieldDecl *field) {
  for (const auto *init : ctor->inits()) {
    if (init->isMemberInitializer() && init->getMember() == field) {
      return init->getInit();
    }
  }
  return field->getInClassInitializer();
}

static bool IsValueDefaultFieldInit(const clang::FieldDecl *field,
                                    const clang::Expr *init) {
  if (auto *default_init = clang::dyn_cast_or_null<clang::CXXDefaultInitExpr>(
          init ? init->IgnoreImplicit() : nullptr)) {
    init = default_init->getExpr();
  }
  if (init && ReferencesThis(init)) {
    return false;
  }
  auto *record =
      field->getType()->getBaseElementTypeUnsafe()->getAsRecordDecl();
  if (!record) {
    return true;
  }
  if (!IsUserDefinedDecl(record) || !HasValueDefaultConstructor(record)) {
    return false;
  }
  if (!init) {
    return true;
  }
  init = init->IgnoreImplicit();
  if (auto *construct = clang::dyn_cast<clang::CXXConstructExpr>(init)) {
    return construct->getConstructor()->isDefaultConstructor() &&
           construct->getNumArgs() == 0;
  }
  if (auto *list = clang::dyn_cast<clang::InitListExpr>(init)) {
    return list->getNumInits() == 0;
  }
  return clang::isa<clang::ImplicitValueInitExpr>(init);
}

bool ConstructsDefaultValue(const clang::CXXConstructorDecl *ctor) {
  auto *parent = ctor->getParent();
  if (!ctor->isDefaultConstructor() || !IsUserDefinedDecl(parent)) {
    return false;
  }
  auto *default_ctor = GetConvertedDefaultConstructor(parent);
  return default_ctor &&
         default_ctor->getCanonicalDecl() == ctor->getCanonicalDecl() &&
         HasValueDefaultConstructor(parent);
}

bool HasValueDefaultConstructor(const clang::RecordDecl *decl) {
  if (IsTriviallyDefaultConstructible(decl)) {
    return true;
  }
  auto *cxx = clang::cast<clang::CXXRecordDecl>(decl);
  auto *ctor = GetConvertedDefaultConstructor(cxx);
  if (!ctor || ctor->getNumParams() != 0 || cxx->isPolymorphic() ||
      cxx->getNumBases() != 0) {
    return false;
  }
  auto *definition =
      clang::dyn_cast_or_null<clang::CXXConstructorDecl>(ctor->getDefinition());
  // Every translation unit that sees the record must make the same choice, so
  // the definition must be in the file that defines the record.
  auto &src_mgr = cxx->getASTContext().getSourceManager();
  if (!definition ||
      src_mgr.getFileID(src_mgr.getExpansionLoc(definition->getLocation())) !=
          src_mgr.getFileID(src_mgr.getExpansionLoc(cxx->getLocation()))) {
    return false;
  }
  if (auto *body = definition->getBody()) {
    auto *compound = clang::dyn_cast<clang::CompoundStmt>(body);
    if (!compound || !compound->body_empty()) {
      return false;
    }
  }
  return llvm::all_of(cxx->fields(), [&](const clang::FieldDecl *field) {
    return IsValueDefaultFieldInit(field,
                                   GetFieldInitializer(definition, field));
  });
}

bool DefaultInitHasSideEffects(const clang::ASTContext &ctx,
                               clang::QualType type) {
  auto *record = ctx.getBaseElementType(type)->getAsCXXRecordDecl();
  if (!record || record->hasTrivialDefaultConstructor()) {
    return false;
  }
  if (!record->hasDefaultConstructor() ||
      record->hasUserProvidedDefaultConstructor()) {
    return true;
  }
  for (const auto &base : record->bases()) {
    if (DefaultInitHasSideEffects(ctx, base.getType())) {
      return true;
    }
  }
  for (auto *field : record->fields()) {
    if (auto *init = field->getInClassInitializer()) {
      if (init->HasSideEffects(ctx)) {
        return true;
      }
    } else if (DefaultInitHasSideEffects(ctx, field->getType())) {
      return true;
    }
  }
  return false;
}

bool ReadsMemory(const clang::Stmt *stmt) {
  return AnyStmt(stmt, [](const clang::Stmt *s) {
    auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(s);
    return cast && cast->getCastKind() == clang::CK_LValueToRValue;
  });
}

bool CreatesTemporary(const clang::Stmt *stmt) {
  return AnyStmt(stmt, [](const clang::Stmt *s) {
    return clang::isa<clang::MaterializeTemporaryExpr>(s);
  });
}

bool ReferencesThis(const clang::Stmt *stmt) {
  return AnyStmt(stmt, [](const clang::Stmt *s) {
    return clang::isa<clang::CXXThisExpr>(s);
  });
}

std::vector<clang::Expr *>
BuildUnifiedArgs(clang::Expr *expr, clang::Expr **args, unsigned num_args) {
  std::vector<clang::Expr *> all_args;
  if (auto *mcall = clang::dyn_cast<clang::CXXMemberCallExpr>(expr)) {
    all_args.push_back(mcall->getImplicitObjectArgument());
  } else if (auto *member = clang::dyn_cast<clang::MemberExpr>(expr)) {
    auto *base = RuleDecls::GetMacroMemberBase(
        member->getMemberDecl()->getASTContext().getSourceManager(), member);
    all_args.push_back(
        const_cast<clang::Expr *>(base ? base : member->getBase()));
  }
  for (unsigned i = 0; i < num_args; ++i) {
    all_args.push_back(args[i]);
  }
  return all_args;
}

clang::Expr *BuildInitExpr(clang::Sema &sema, clang::QualType type,
                           llvm::ArrayRef<clang::Expr *> args,
                           clang::SourceLocation loc) {
  llvm::SmallVector<clang::Expr *, 4> init_args(args.begin(), args.end());
  auto kind = args.size() == 1 && clang::isa<clang::InitListExpr>(
                                      args[0]->IgnoreParenImpCasts())
                  ? clang::InitializationKind::CreateDirectList(loc)
                  : clang::InitializationKind::CreateDirect(loc, {}, {});
  auto entity = clang::InitializedEntity::InitializeTemporary(type);
  clang::InitializationSequence seq(sema, entity, kind, init_args);
  if (!seq) {
    return nullptr;
  }

  auto result = seq.Perform(sema, entity, kind, init_args);
  if (result.isInvalid()) {
    return nullptr;
  }

  return result.get();
}

bool EvaluateTypeTrait(clang::Sema &sema, clang::TypeTrait kind,
                       llvm::ArrayRef<clang::QualType> types) {
  auto &ctx = sema.getASTContext();
  llvm::SmallVector<clang::TypeSourceInfo *, 2> args;
  for (auto type : types) {
    args.push_back(ctx.getTrivialTypeSourceInfo(type));
  }
  auto result = sema.BuildTypeTrait(kind, {}, args, {});
  assert(result.isUsable());
  return clang::cast<clang::TypeTraitExpr>(result.get())->getBoolValue();
}

static const clang::TypedefNameDecl *
GetMemberTypedef(const clang::CXXRecordDecl *decl, llvm::StringRef name) {
  for (auto *found : decl->lookup(&decl->getASTContext().Idents.get(name))) {
    if (auto *type = clang::dyn_cast<clang::TypedefNameDecl>(found)) {
      return type;
    }
  }
  return nullptr;
}

static bool HasDefinedMemberFunction(const clang::CXXRecordDecl *decl,
                                     llvm::StringRef name) {
  for (auto *found : decl->lookup(&decl->getASTContext().Idents.get(name))) {
    if (auto *function = clang::dyn_cast<clang::FunctionDecl>(found);
        function && function->isDefined()) {
      return true;
    }
  }
  return false;
}

static bool GetAllocatorFact(clang::Sema &sema,
                             const clang::CXXRecordDecl *decl,
                             llvm::StringRef name, bool fallback) {
  auto *member = GetMemberTypedef(decl, name);
  if (!member) {
    return fallback;
  }
  auto type = member->getUnderlyingType();
  auto loc = member->getLocation();
  [[maybe_unused]] bool complete = sema.isCompleteType(loc, type);
  assert(complete);
  clang::LookupResult result(sema, &sema.getASTContext().Idents.get("value"),
                             loc, clang::Sema::LookupMemberName);
  sema.LookupQualifiedName(result, type->getAsCXXRecordDecl());
  auto *value = result.getAsSingle<clang::VarDecl>();
  assert(value);
  auto *evaluated = value->evaluateValue();
  assert(evaluated);
  return evaluated->getInt().getBoolValue();
}

bool IsCpp17Allocator(const clang::CXXRecordDecl *decl) {
  return GetMemberTypedef(decl, "value_type") &&
         HasDefinedMemberFunction(decl, "allocate") &&
         HasDefinedMemberFunction(decl, "deallocate");
}

void InstantiateAllocatorMembers(clang::Sema &sema,
                                 clang::CXXRecordDecl *decl) {
  auto &idents = sema.getASTContext().Idents;
  if (!clang::isa<clang::ClassTemplateSpecializationDecl>(decl) ||
      !GetMemberTypedef(decl, "value_type") ||
      decl->lookup(&idents.get("allocate")).empty() ||
      decl->lookup(&idents.get("deallocate")).empty()) {
    return;
  }
  TranslationUnitScope tu_scope(sema);
  for (auto *name : {"allocate", "deallocate"}) {
    for (auto *found : decl->lookup(&idents.get(name))) {
      auto *method = clang::dyn_cast<clang::CXXMethodDecl>(found);
      if (!method || method->isDefined()) {
        continue;
      }
      auto *pattern = method->getTemplateInstantiationPattern();
      if (!pattern || !pattern->isDefined()) {
        continue;
      }
      clang::DiagnosticErrorTrap errors(sema.getDiagnostics());
      clang::Sema::GlobalEagerInstantiationScope instantiations(
          sema, /*Enabled=*/true, /*AtEndOfTU=*/false);
      sema.InstantiateFunctionDefinition(decl->getLocation(), method);
      instantiations.perform();
      assert(!errors.hasErrorOccurred() && method->isDefined());
    }
  }
}

clang::QualType GetAllocatorMemberType(const clang::CXXRecordDecl *decl,
                                       llvm::StringRef name) {
  auto *member = GetMemberTypedef(decl, name);
  return member ? member->getUnderlyingType() : clang::QualType();
}

std::vector<const char *>
GetTrueAllocatorFacts(clang::Sema &sema, const clang::CXXRecordDecl *decl) {
  auto is_empty =
      EvaluateTypeTrait(sema, clang::UTT_IsEmpty,
                        {sema.getASTContext().getCanonicalTagType(decl)});
  std::vector<const char *> facts;
  for (auto [name, fallback] :
       {std::pair{"propagate_on_container_copy_assignment", false},
        std::pair{"propagate_on_container_move_assignment", false},
        std::pair{"propagate_on_container_swap", false},
        std::pair{"is_always_equal", is_empty}}) {
    if (GetAllocatorFact(sema, decl, name, fallback)) {
      facts.push_back(name);
    }
  }
  return facts;
}

clang::Expr *GetCallee(clang::CallExpr *expr) {
  if (auto op_call = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
    if (op_call->getOperator() == clang::OO_Call) {
      return op_call->getArg(0);
    }
  }
  if (auto member_call = clang::dyn_cast<clang::CXXMemberCallExpr>(expr);
      member_call && AsLambdaOperatorCall(member_call->getMethodDecl())) {
    return member_call->getImplicitObjectArgument();
  }
  return expr->getCallee();
}

bool HasReceiver(clang::Expr *expr) {
  if (clang::isa<clang::CXXMemberCallExpr, clang::MemberExpr>(expr))
    return true;
  if (auto *opcall = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
    if (auto *callee = opcall->getCalleeDecl()) {
      return clang::isa<clang::CXXMethodDecl>(callee);
    }
  }
  return false;
}

std::optional<clang::QualType> GetParamType(clang::Expr *expr,
                                            unsigned arg_idx) {
  const clang::FunctionDecl *fn = nullptr;
  if (auto *call = clang::dyn_cast<clang::CallExpr>(expr)) {
    fn = call->getDirectCallee();
  } else if (auto *ctor = clang::dyn_cast<clang::CXXConstructExpr>(expr)) {
    fn = ctor->getConstructor();
  }
  if (!fn) {
    return std::nullopt;
  }
  unsigned param_idx = arg_idx - HasReceiver(expr);
  if (param_idx >= fn->getNumParams()) {
    return std::nullopt;
  }
  return fn->getParamDecl(param_idx)->getType();
}

bool IsUserCall(clang::ASTContext &ctx, const clang::Expr *expr) {
  if (auto *construct =
          clang::dyn_cast_or_null<clang::CXXConstructExpr>(expr)) {
    return IsUserDefinedDecl(construct->getConstructor()->getParent());
  }
  auto *call = clang::dyn_cast_or_null<clang::CallExpr>(expr);
  return call && !Mapper::Contains(ctx, call);
}

bool CallCanReturnArg(clang::ASTContext &ctx, clang::Expr *expr,
                      unsigned arg_idx) {
  if (clang::isa<clang::CXXConstructExpr>(expr)) {
    return false;
  }
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  auto *fn = call ? call->getDirectCallee() : nullptr;
  if (!fn) {
    return true;
  }
  auto result = fn->getReturnType();
  if (result->isPointerType()) {
    return true;
  }
  if (!result->isReferenceType()) {
    return false;
  }
  auto param = GetParamType(expr, arg_idx);
  return !param || ctx.hasSameType(*param, result);
}

std::optional<clang::QualType> GetParamImplicitConvertTarget(clang::Expr *expr,
                                                             unsigned arg_idx) {
  auto type = GetParamType(expr, arg_idx);
  if (!type) {
    return std::nullopt;
  }
  return type->getNonReferenceType();
}

bool IsAliasOfInit(clang::ASTContext &ctx, const clang::VarDecl *var) {
  auto *init = var->getInit();
  return var->isImplicit() && var->getType()->isReferenceType() && init &&
         init->isGLValue() && !init->HasSideEffects(ctx);
}

bool IsVaListType(clang::QualType type) {
  for (auto t = type; !t.isNull();) {
    if (auto *adjusted = t->getAs<clang::AdjustedType>()) {
      // Possibly decayed va_list
      t = adjusted->getOriginalType();
      continue;
    } else if (auto *typedef_type = t->getAs<clang::TypedefType>()) {
      // Typedef'ed va_list
      if (auto decl = typedef_type->getDecl()) {
        if (decl->getName().contains("va_list")) {
          return true;
        }
        t = decl->getUnderlyingType();
        continue;
      }
    }
    break;
  }
  return false;
}

static bool IsBuiltinCall(const clang::CallExpr *expr, unsigned id) {
  auto *fn = expr->getDirectCallee();
  return fn && fn->getBuiltinID() == id;
}

bool IsBuiltinVaStart(const clang::CallExpr *expr) {
  return IsBuiltinCall(expr, clang::Builtin::BI__builtin_va_start);
}

bool IsBuiltinVaEnd(const clang::CallExpr *expr) {
  return IsBuiltinCall(expr, clang::Builtin::BI__builtin_va_end);
}

bool IsBuiltinVaCopy(const clang::CallExpr *expr) {
  return IsBuiltinCall(expr, clang::Builtin::BI__builtin_va_copy);
}

bool IsConstantEvaluatedQuery(const clang::CallExpr *expr) {
  return expr->getBuiltinCallee() ==
             clang::Builtin::BI__builtin_is_constant_evaluated ||
         IsStdDecl(expr->getDirectCallee(), "is_constant_evaluated");
}

bool HasConstantEvaluatedInit(const clang::ASTContext &ctx,
                              const clang::VarDecl *decl) {
  return decl->isUsableInConstantExpressions(ctx) ||
         decl->hasConstantInitialization();
}

bool NeedsImplicitScalarCast(clang::ASTContext &ctx, clang::QualType from,
                             clang::QualType to) {
  return !from.isNull() && !to.isNull() && from->isIntegerType() &&
         to->isIntegerType() &&
         from.getCanonicalType().getUnqualifiedType() ==
             to.getCanonicalType().getUnqualifiedType() &&
         Mapper::Map(ctx, from) != Mapper::Map(ctx, to);
}

clang::QualType GetExprPointee(clang::ASTContext &ctx, const clang::Expr *from,
                               clang::QualType to) {
  // A call like std::move(x) is translated as x, whose type is written with
  // the typedefs that the type of the call loses.
  auto type = IgnoreTransparentStdCall(ctx, from)
                  ->IgnoreImplicit()
                  ->getType()
                  .getNonReferenceType();
  if (to->isReferenceType()) {
    return type;
  }
  if (auto *array = ctx.getAsArrayType(type)) {
    return array->getElementType();
  }
  if (type->isPointerType()) {
    return type->getPointeeType();
  }
  if (type->isFunctionType()) {
    return type;
  }
  return {};
}

static bool PointeeMappingDiffers(Converter &converter, clang::QualType from,
                                  clang::QualType to) {
  auto &ctx = converter.GetASTContext();
  while (true) {
    if ((from->isPointerType() && to->isPointerType()) ||
        (from->isReferenceType() && to->isReferenceType())) {
      from = from->getPointeeType();
      to = to->getPointeeType();
    } else if (auto *from_array = ctx.getAsArrayType(from),
               *to_array = ctx.getAsArrayType(to);
               from_array && to_array) {
      from = from_array->getElementType();
      to = to_array->getElementType();
    } else {
      break;
    }
  }
  if (auto *from_fn = from->getAs<clang::FunctionProtoType>(),
      *to_fn = to->getAs<clang::FunctionProtoType>();
      from_fn && to_fn && from_fn->getNumParams() == to_fn->getNumParams()) {
    if (PointeeMappingDiffers(converter, from_fn->getReturnType(),
                              to_fn->getReturnType())) {
      return true;
    }
    for (unsigned i = 0; i < from_fn->getNumParams(); ++i) {
      if (PointeeMappingDiffers(converter, from_fn->getParamType(i),
                                to_fn->getParamType(i))) {
        return true;
      }
    }
    return false;
  }
  return from.getCanonicalType().getUnqualifiedType() ==
             to.getCanonicalType().getUnqualifiedType() &&
         Mapper::Map(converter, from) != Mapper::Map(converter, to);
}

bool NeedsImplicitPointeeCast(Converter &converter, const clang::Expr *from,
                              clang::QualType to) {
  auto &ctx = converter.GetASTContext();
  if (!to->isReferenceType() && !to->isPointerType()) {
    return false;
  }
  if (to->isReferenceType() &&
      clang::isa<clang::MaterializeTemporaryExpr>(from->IgnoreImpCasts())) {
    return false;
  }
  auto pointee = GetExprPointee(ctx, from, to);
  return !pointee.isNull() &&
         PointeeMappingDiffers(converter, pointee, to->getPointeeType());
}

bool NeedsRefBindingTemp(clang::ASTContext &ctx, const clang::Expr *arg,
                         clang::QualType param_type) {
  if (!param_type->isReferenceType()) {
    return false;
  }
  // Materialize a prvalue into a const lvalue reference:
  //   void foo(const int &) {}
  //   foo(1)
  if (clang::isa<clang::MaterializeTemporaryExpr>(arg)) {
    return true;
  }
  // Not a MaterializeTemporaryExpr: the lvalue arg binds directly because it
  // has the same underlying C type as the param, but the Rust types differ so a
  // temp is still needed for the cast:
  //   void foo(const size_t &) {}     <-- size_t        -> usize
  //   unsigned long x = 1; foo(x);    <-- unsigned long -> u64
  return param_type->getPointeeType().isConstQualified() &&
         NeedsImplicitScalarCast(ctx, arg->IgnoreImplicit()->getType(),
                                 param_type.getNonReferenceType());
}

std::optional<clang::QualType>
GetRefBindingTempType(clang::ASTContext &ctx, const clang::CallExpr *call,
                      unsigned i) {
  auto *decl = call->getCalleeDecl();
  auto *fn = decl ? decl->getAsFunction() : nullptr;
  if (!fn || i >= fn->getNumParams()) {
    return std::nullopt;
  }
  // The object of a call to a member operator is its first argument.
  unsigned arg = i + (clang::isa<clang::CXXOperatorCallExpr>(call) &&
                      clang::isa<clang::CXXMethodDecl>(fn));
  if (arg >= call->getNumArgs()) {
    return std::nullopt;
  }
  auto param_type = fn->getParamDecl(i)->getType();
  if (!NeedsRefBindingTemp(ctx, call->getArg(arg), param_type)) {
    return std::nullopt;
  }
  return param_type;
}

clang::Expr *IgnoreTransparentUnion(clang::Expr *expr) {
  auto *literal = clang::dyn_cast<clang::CompoundLiteralExpr>(expr);
  auto *record = literal ? literal->getType()->getAsRecordDecl() : nullptr;
  if (!record || !record->hasAttr<clang::TransparentUnionAttr>()) {
    return expr;
  }
  auto *init = clang::cast<clang::InitListExpr>(literal->getInitializer());
  assert(init->getNumInits() == 1);
  return init->getInit(0);
}

bool IsTypedefMappedType(clang::ASTContext &ctx, clang::QualType type) {
  return Mapper::Map(ctx, type) != Mapper::Map(ctx, type.getCanonicalType());
}

std::optional<clang::QualType> GetOperandImplicitConversionTarget(
    clang::ASTContext &ctx, const clang::BinaryOperator *op,
    const clang::Expr *operand, const clang::Expr *sibling) {
  if (op->isComparisonOp()) {
    if (NeedsImplicitScalarCast(ctx, operand->getType(), sibling->getType()) &&
        IsTypedefMappedType(ctx, sibling->getType()) &&
        !IsTypedefMappedType(ctx, operand->getType())) {
      return sibling->getType();
    }
    return std::nullopt;
  }
  if ((op->isAdditiveOp() || op->isMultiplicativeOp() || op->isBitwiseOp()) &&
      NeedsImplicitScalarCast(ctx, operand->getType(), op->getType())) {
    return op->getType();
  }
  return std::nullopt;
}

bool IsTransparentStdCall(clang::ASTContext &ctx, const clang::CallExpr *expr) {
  auto *rule = RuleRegistry::GetExprRule(ctx, expr);
  if (!rule || rule->body.size() != 1 ||
      !RuleRegistry::ReturnsReference(expr) ||
      clang::isa<clang::CXXMemberCallExpr>(expr) || expr->getNumArgs() == 0) {
    return false;
  }
  // The rule returns its argument, or a reference to it.
  auto *operand = rule->refExprOperand();
  auto &body = operand ? *operand : rule->body;
  auto *ph = body.size() == 1
                 ? std::get_if<TranslationRule::PlaceholderFragment>(&body[0])
                 : nullptr;
  return ph && ph->n == 0 &&
         ctx.hasSameUnqualifiedType(expr->getArg(0)->getType(),
                                    expr->getType());
}

const clang::Expr *IgnoreTransparentStdCall(clang::ASTContext &ctx,
                                            const clang::Expr *expr) {
  if (const auto *call =
          clang::dyn_cast<clang::CallExpr>(expr->IgnoreParenImpCasts());
      call && IsTransparentStdCall(ctx, call)) {
    return call->getArg(0);
  }
  return expr;
}

bool IsTemporaryObject(clang::ASTContext &ctx, const clang::Expr *expr) {
  const auto *operand = IgnoreTransparentStdCall(ctx, expr);
  if (operand != expr) {
    return !operand->isGLValue();
  }
  if (clang::isa<clang::MaterializeTemporaryExpr>(expr->IgnoreImpCasts())) {
    return true;
  }
  return !expr->isLValue();
}

bool ContainsVAArgExpr(const clang::Stmt *stmt) {
  return AnyStmt(stmt, [](const clang::Stmt *s) {
    return clang::isa<clang::VAArgExpr>(s);
  });
}

clang::Expr *NormalizeToBool(clang::Expr *expr, clang::ASTContext &ctx) {
  if (expr->getType()->isBooleanType()) {
    return expr;
  }

  // If logical not returns integer, then craft a new logical not that returns
  // bool.
  if (auto bin = clang::dyn_cast<clang::UnaryOperator>(expr)) {
    if (bin->getOpcode() == clang::UO_LNot) {
      return clang::UnaryOperator::Create(
          ctx, bin->getSubExpr(), clang::UO_LNot, ctx.BoolTy, clang::VK_PRValue,
          clang::OK_Ordinary, clang::SourceLocation(), false,
          clang::FPOptionsOverride());
    }
  }

  // Either to pointer -> bool, or int -> bool.
  clang::CastKind cast_kind;
  if (expr->getType()->isPointerType()) {
    cast_kind = clang::CK_PointerToBoolean;
  } else if (expr->getType()->isFloatingType()) {
    cast_kind = clang::CK_FloatingToBoolean;
  } else /* expr->getType()->isIntegerType() */ {
    cast_kind = clang::CK_IntegralToBoolean;
  }

  return clang::ImplicitCastExpr::Create(
      ctx, ctx.BoolTy, cast_kind, expr,
      /*BasePath=*/nullptr, clang::VK_PRValue, clang::FPOptionsOverride());
}

static clang::Stmt *GetLastStmtOfSwitchCase(clang::SwitchCase *c) {
  clang::Stmt *cur = c->getSubStmt();
  while (auto *sc = clang::dyn_cast<clang::SwitchCase>(cur)) {
    cur = sc->getSubStmt();
  }
  return cur;
}

static bool CaseChainHasDefault(clang::SwitchCase *c) {
  for (clang::Stmt *cur = c;;) {
    if (clang::isa<clang::DefaultStmt>(cur)) {
      return true;
    }
    auto *sc = clang::dyn_cast<clang::SwitchCase>(cur);
    if (!sc) {
      return false;
    }
    cur = sc->getSubStmt();
  }
}

static bool SwitchCaseHasFallthrough(clang::Stmt *stmt) {
  if (!stmt) {
    return false;
  }
  if (auto *compound = clang::dyn_cast<clang::CompoundStmt>(stmt)) {
    if (compound->body_empty()) {
      return true;
    }
    return SwitchCaseHasFallthrough(compound->body_back());
  }
  if (auto *attributed = clang::dyn_cast<clang::AttributedStmt>(stmt)) {
    return SwitchCaseHasFallthrough(attributed->getSubStmt());
  }
  if (clang::isa<clang::BreakStmt>(stmt) ||
      clang::isa<clang::ContinueStmt>(stmt) ||
      clang::isa<clang::ReturnStmt>(stmt) ||
      clang::isa<clang::GotoStmt>(stmt)) {
    return false;
  }
  return true;
}

std::vector<SwitchArm> AnalyzeSwitchArms(clang::CompoundStmt *body) {
  std::vector<SwitchArm> arms;
  for (clang::Stmt *s : body->body()) {
    llvm::StringRef label;
    clang::Stmt *inner = s;
    if (auto *outer = clang::dyn_cast<clang::LabelStmt>(inner)) {
      label = outer->getDecl()->getName();
      do {
        inner = clang::cast<clang::LabelStmt>(inner)->getSubStmt();
      } while (clang::isa<clang::LabelStmt>(inner));
    }
    auto *attributed = clang::dyn_cast<clang::AttributedStmt>(inner);
    if (attributed && clang::isa<clang::SwitchCase>(attributed->getSubStmt())) {
      inner = attributed->getSubStmt();
    }

    if (auto *sc = clang::dyn_cast<clang::SwitchCase>(inner)) {
      arms.emplace_back(std::vector<clang::Stmt *>{GetLastStmtOfSwitchCase(sc)},
                        label, sc, CaseChainHasDefault(sc),
                        /*has_fallthrough=*/false,
                        attributed && clang::Stmt::getLikelihood(attributed) ==
                                          clang::Stmt::LH_Unlikely);
    } else if (!arms.empty()) {
      arms.back().body.push_back(s);
    }
  }

  for (SwitchArm &arm : arms) {
    arm.has_fallthrough =
        arm.body.empty() || SwitchCaseHasFallthrough(arm.body.back());
  }
  return arms;
}

bool CompoundHasTopLevelLabel(const clang::CompoundStmt *compound) {
  for (const auto *child : compound->body()) {
    if (clang::isa<clang::LabelStmt>(child)) {
      return true;
    }
  }
  return false;
}

std::string_view Trim(std::string_view s) {
  auto is_space = [](unsigned char c) { return std::isspace(c); };
  auto b = std::find_if_not(s.begin(), s.end(), is_space);
  auto e = std::find_if_not(s.rbegin(), s.rend(), is_space).base();
  return {b, e};
}

void Unwrap(std::string &s, std::string_view prefix, std::string_view suffix) {
  auto trimmed = Trim(s);
  if (trimmed.starts_with(prefix) && trimmed.ends_with(suffix)) {
    assert(trimmed.size() >= prefix.size() + suffix.size() &&
           "prefix and suffix overlap in s");
    trimmed.remove_prefix(prefix.size());
    trimmed.remove_suffix(suffix.size());
    s = std::string(trimmed);
  }
}

void ReplaceAll(std::string &str, std::string_view from, std::string_view to) {
  size_t pos = 0;
  while ((pos = str.find(from, pos)) != std::string::npos) {
    str.replace(pos, from.size(), to);
    pos += to.size();
  }
}

const char *GetConstCastSuffix(clang::QualType to, clang::QualType from) {
  if (to.isConstQualified() == from.isConstQualified() ||
      to.getCanonicalType().getUnqualifiedType() !=
          from.getCanonicalType().getUnqualifiedType()) {
    return nullptr;
  }
  return to.isConstQualified() ? ".cast_const()" : ".cast_mut()";
}

} // namespace cpp2rust

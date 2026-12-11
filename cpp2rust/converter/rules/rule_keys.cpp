// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/rules/rule_keys.h"

#include <clang/AST/DeclCXX.h>
#include <clang/AST/DeclTemplate.h>
#include <clang/AST/ExprCXX.h>
#include <clang/Basic/OperatorKinds.h>
#include <clang/Basic/SourceManager.h>
#include <clang/Lex/Lexer.h>
#include <clang/Sema/Sema.h>
#include <clang/Sema/TemplateDeduction.h>
#include <llvm/ADT/STLExtras.h>

#include <cassert>
#include <optional>
#include <vector>

#include "converter/converter_lib.h"
#include "converter/rules/decls.h"

namespace cpp2rust::RuleKeys {

namespace {

const clang::Decl *getParent(clang::QualType type) {
  type = type.getNonReferenceType();
  if (type->isPointerType()) {
    type = type->getPointeeType();
  }
  if (auto spec = type->getAs<clang::TemplateSpecializationType>()) {
    if (auto tmpl = llvm::dyn_cast_or_null<clang::ClassTemplateDecl>(
            spec->getTemplateName().getAsTemplateDecl())) {
      return tmpl->getCanonicalDecl();
    }
    return nullptr;
  }
  auto record = type->getAsCXXRecordDecl();
  if (!record) {
    return nullptr;
  }
  if (auto spec =
          llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(record)) {
    return spec->getSpecializedTemplate()->getCanonicalDecl();
  }
  if (auto tmpl = record->getDescribedClassTemplate()) {
    return tmpl->getCanonicalDecl();
  }
  return record->getCanonicalDecl();
}

const clang::Decl *getParent(const clang::Decl *decl) {
  if (auto record =
          llvm::dyn_cast<clang::CXXRecordDecl>(decl->getDeclContext())) {
    return getParent(decl->getASTContext().getCanonicalTagType(record));
  }
  return nullptr;
}

llvm::SmallVector<clang::CXXRecordDecl *>
matchingDefinitions(clang::Sema &sema, clang::ClassTemplateDecl *tmpl,
                    const clang::TemplateSpecializationType *spec) {
  llvm::SmallVector<clang::ClassTemplatePartialSpecializationDecl *> partials;
  tmpl->getPartialSpecializations(partials);
  llvm::SmallVector<clang::CXXRecordDecl *> records;
  for (auto partial : partials) {
    RuleDecls::Trial trial(sema);
    clang::sema::TemplateDeductionInfo info(partial->getLocation());
    if (sema.DeduceTemplateArguments(partial, spec->template_arguments(),
                                     info) ==
            clang::TemplateDeductionResult::Success &&
        !trial.failed()) {
      records.push_back(partial);
    }
  }
  if (records.empty()) {
    records.push_back(tmpl->getTemplatedDecl());
  }
  return records;
}

std::vector<clang::QualType> resolveMemberType(clang::Sema &sema,
                                               clang::QualType type) {
  auto member = type->getAs<clang::DependentNameType>();
  if (!member) {
    return {type};
  }
  auto qualifier = member->getQualifier().getAsType();
  assert(qualifier && "member type is not qualified by a type");
  std::vector<clang::QualType> resolved;
  for (auto owner : resolveMemberType(sema, clang::QualType(qualifier, 0))) {
    auto spec = owner->getAs<clang::TemplateSpecializationType>();
    auto tmpl = spec ? llvm::dyn_cast_or_null<clang::ClassTemplateDecl>(
                           spec->getTemplateName().getAsTemplateDecl())
                     : nullptr;
    if (!tmpl) {
      continue;
    }
    for (auto record : matchingDefinitions(sema, tmpl, spec)) {
      if (!record->hasDefinition()) {
        continue;
      }
      for (auto decl :
           record->getDefinition()->lookup(member->getIdentifier())) {
        if (auto alias = llvm::dyn_cast<clang::TypedefNameDecl>(decl)) {
          auto types = resolveMemberType(sema, alias->getUnderlyingType());
          resolved.insert(resolved.end(), types.begin(), types.end());
        }
      }
    }
  }
  return resolved;
}

ExprKey getOperatorKey(clang::ASTContext &ctx,
                       clang::OverloadedOperatorKind op) {
  return Unqualified{ctx.DeclarationNames.getCXXOperatorName(op)};
}

std::optional<ExprKey> getConstructorKey(const clang::Decl *parent) {
  if (!parent) {
    return std::nullopt;
  }
  return Constructor{parent};
}

std::optional<ExprKey> getMemberKey(const clang::Decl *parent,
                                    clang::DeclarationName name) {
  if (name.getNameKind() == clang::DeclarationName::CXXConversionFunctionName) {
    return getConstructorKey(parent);
  }
  if (!parent) {
    return Unqualified{name};
  }
  return Member{parent, name};
}

std::optional<ExprKey> getDestructorKey(clang::ASTContext &ctx,
                                        const clang::Decl *parent) {
  if (!parent) {
    return std::nullopt;
  }
  auto record = llvm::dyn_cast<clang::CXXRecordDecl>(parent);
  if (auto tmpl = llvm::dyn_cast<clang::ClassTemplateDecl>(parent)) {
    record = tmpl->getTemplatedDecl();
  }
  if (!record) {
    return std::nullopt;
  }
  return Member{parent, ctx.DeclarationNames.getCXXDestructorName(
                            ctx.getCanonicalTagType(record))};
}

} // namespace

std::optional<ExprKey> GetDeclKey(const clang::NamedDecl *decl) {
  if (auto ctor = llvm::dyn_cast<clang::CXXConstructorDecl>(decl)) {
    return getConstructorKey(getParent(ctor));
  }
  if (llvm::isa<clang::CXXDestructorDecl>(decl)) {
    return getDestructorKey(decl->getASTContext(), getParent(decl));
  }
  return getMemberKey(getParent(decl), decl->getDeclName());
}

std::optional<ExprKey> GetExprKey(clang::ASTContext &ctx,
                                  const clang::Expr *expr) {
  expr = RuleDecls::SkipImplicit(expr);
  if (llvm::isa<clang::IntegerLiteral, clang::AtomicExpr>(expr) &&
      expr->getBeginLoc().isMacroID()) {
    auto macro = clang::Lexer::getImmediateMacroName(
        expr->getBeginLoc(), ctx.getSourceManager(), ctx.getLangOpts());
    return Unqualified{clang::DeclarationName(&ctx.Idents.get(macro))};
  }
  if (auto rewritten =
          llvm::dyn_cast<clang::CXXRewrittenBinaryOperator>(expr)) {
    return getOperatorKey(ctx, clang::BinaryOperator::getOverloadedOperator(
                                   rewritten->getOperator()));
  }
  if (auto cast = llvm::dyn_cast<clang::ExplicitCastExpr>(expr)) {
    return GetExprKey(ctx, cast->getSubExpr());
  }
  if (auto construct = llvm::dyn_cast<clang::CXXConstructExpr>(expr)) {
    return GetDeclKey(construct->getConstructor());
  }
  if (auto construct =
          llvm::dyn_cast<clang::CXXUnresolvedConstructExpr>(expr)) {
    return getConstructorKey(getParent(construct->getTypeAsWritten()));
  }
  if (auto call = llvm::dyn_cast<clang::CallExpr>(expr)) {
    if (auto member = llvm::dyn_cast<clang::MemberExpr>(
            call->getCallee()->IgnoreParenImpCasts())) {
      return GetDeclKey(GetFoundMemberDecl(member));
    }
    if (auto callee = call->getDirectCallee()) {
      return GetDeclKey(callee);
    }
    return GetExprKey(ctx, call->getCallee());
  }
  if (auto dtor = llvm::dyn_cast<clang::CXXPseudoDestructorExpr>(expr)) {
    return getDestructorKey(ctx, getParent(dtor->getBase()->getType()));
  }
  if (auto member = llvm::dyn_cast<clang::UnresolvedMemberExpr>(expr)) {
    return getMemberKey(getParent(member->getBaseType()),
                        member->getMemberName());
  }
  if (auto member = llvm::dyn_cast<clang::CXXDependentScopeMemberExpr>(expr)) {
    return getMemberKey(getParent(member->getBaseType()), member->getMember());
  }
  if (auto lookup = llvm::dyn_cast<clang::UnresolvedLookupExpr>(expr)) {
    return Unqualified{lookup->getName()};
  }
  if (auto ref = llvm::dyn_cast<clang::DependentScopeDeclRefExpr>(expr)) {
    return Unqualified{ref->getDeclName()};
  }
  if (auto member = llvm::dyn_cast<clang::MemberExpr>(expr)) {
    auto &sm = ctx.getSourceManager();
    if (RuleDecls::GetMacroMemberBase(sm, member)) {
      auto macro = clang::Lexer::getImmediateMacroName(member->getMemberLoc(),
                                                       sm, ctx.getLangOpts());
      return Unqualified{clang::DeclarationName(&ctx.Idents.get(macro))};
    }
    return GetDeclKey(GetFoundMemberDecl(member));
  }
  if (auto ref = llvm::dyn_cast<clang::DeclRefExpr>(expr)) {
    return GetDeclKey(ref->getDecl());
  }
  if (auto binary = llvm::dyn_cast<clang::BinaryOperator>(expr)) {
    return getOperatorKey(
        ctx, clang::BinaryOperator::getOverloadedOperator(binary->getOpcode()));
  }
  if (auto unary = llvm::dyn_cast<clang::UnaryOperator>(expr)) {
    return getOperatorKey(
        ctx, clang::UnaryOperator::getOverloadedOperator(unary->getOpcode()));
  }
  if (llvm::isa<clang::ArraySubscriptExpr>(expr)) {
    return getOperatorKey(ctx, clang::OO_Subscript);
  }
  if (auto list = llvm::dyn_cast<clang::InitListExpr>(expr);
      list && list->getType()->isRecordType()) {
    return getConstructorKey(getParent(list->getType()));
  }
  if (llvm::isa<clang::CXXStdInitializerListExpr>(expr)) {
    return getConstructorKey(getParent(expr->getType()));
  }
  return std::nullopt;
}

std::vector<ExprKey> GetExprKeys(clang::Sema &sema,
                                 const clang::NamedDecl *rule) {
  auto &ctx = sema.Context;
  if (auto var = llvm::dyn_cast<clang::VarDecl>(rule)) {
    auto key = GetExprKey(ctx, var->getInit());
    assert(key && "expression rule has no key");
    return {*key};
  }
  auto returned =
      RuleDecls::SkipImplicit(RuleDecls::GetReturned(rule->getAsFunction()));
  if (auto construct =
          llvm::dyn_cast<clang::CXXUnresolvedConstructExpr>(returned)) {
    std::vector<ExprKey> keys;
    for (auto type : resolveMemberType(sema, construct->getTypeAsWritten())) {
      if (type->getAs<clang::TemplateTypeParmType>()) {
        if (!llvm::is_contained(keys, ExprKey{kAnyConstructor})) {
          keys.push_back(kAnyConstructor);
        }
        continue;
      }
      auto key = getConstructorKey(getParent(type));
      assert(key && "expression rule has no key");
      if (!llvm::is_contained(keys, *key)) {
        keys.push_back(*key);
      }
    }
    return keys;
  }
  auto key = GetExprKey(ctx, returned);
  assert(key && "expression rule has no key");
  return {*key};
}

std::optional<TypeKey> GetTypeKey(clang::QualType type) {
  type = type.getCanonicalType().getUnqualifiedType();
  if (auto parent = getParent(type)) {
    return parent;
  }
  if (auto tag = type->getAsTagDecl()) {
    return tag->getCanonicalDecl();
  }
  if (type->isDependentType()) {
    return std::nullopt;
  }
  return type.getTypePtr();
}

std::vector<TypeKey> GetTypeKeys(clang::Sema &sema,
                                 const clang::NamedDecl *rule) {
  auto alias = llvm::dyn_cast<clang::TypedefNameDecl>(rule);
  if (auto tmpl = llvm::dyn_cast<clang::TypeAliasTemplateDecl>(rule)) {
    alias = tmpl->getTemplatedDecl();
  }
  assert(alias && "type rule is not an alias");
  auto pattern = alias->getUnderlyingType();
  if (pattern->getAs<clang::TemplateTypeParmType>()) {
    return {kAnyClass};
  }
  if (auto member = pattern->getAs<clang::DependentNameType>()) {
    auto qualifier = member->getQualifier().getAsType();
    assert(qualifier && "member type is not qualified by a type");
    auto outermost = qualifier;
    while (auto outer = outermost->getAs<clang::DependentNameType>()) {
      outermost = outer->getQualifier().getAsType();
      assert(outermost && "member type is not qualified by a type");
    }
    auto parent = getParent(clang::QualType(outermost, 0));
    assert(parent && "type rule has no key");
    std::vector<TypeKey> keys{parent};
    auto spec = qualifier->getAs<clang::TemplateSpecializationType>();
    if (outermost == qualifier && spec &&
        llvm::isa_and_nonnull<clang::ClassTemplateDecl>(
            spec->getTemplateName().getAsTemplateDecl())) {
      for (auto resolved : resolveMemberType(sema, pattern)) {
        auto key = GetTypeKey(resolved);
        auto decl = key ? std::get_if<const clang::Decl *>(&*key) : nullptr;
        if (decl && *decl &&
            RuleDecls::IsInternal(llvm::cast<clang::NamedDecl>(*decl)) &&
            !llvm::is_contained(keys, *key)) {
          keys.push_back(*key);
        }
      }
    }
    return keys;
  }
  auto key = GetTypeKey(pattern);
  assert(key && "type rule has no key");
  return {*key};
}

std::vector<TypeKey> GetTypeKeys(clang::ASTContext &ctx, clang::QualType use) {
  std::vector<TypeKey> keys;
  if (auto key = GetTypeKey(use)) {
    keys.push_back(*key);
  }
  if (auto record = use.getCanonicalType()->getAsCXXRecordDecl();
      record && !use->isDependentType() && !IsUserDefinedDecl(record)) {
    keys.push_back(kAnyClass);
  }
  if (auto typedef_type =
          llvm::dyn_cast<clang::TypedefType>(use.getTypePtr())) {
    if (auto owner = llvm::dyn_cast<clang::CXXRecordDecl>(
            typedef_type->getDecl()->getDeclContext())) {
      auto key = GetTypeKey(ctx.getCanonicalTagType(owner));
      if (key && !llvm::is_contained(keys, *key)) {
        keys.push_back(*key);
      }
    }
  }
  return keys;
}

} // namespace cpp2rust::RuleKeys

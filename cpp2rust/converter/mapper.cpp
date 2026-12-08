// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/mapper.h"

#include <clang/AST/ExprCXX.h>

#include <cstdlib>
#include <format>
#include <optional>
#include <utility>
#include <vector>

#include "converter/converter.h"
#include "converter/converter_lib.h"
#include "converter/rules/matcher.h"
#include "converter/rules/registry.h"
#include "converter/translation_rule.h"

namespace cpp2rust::Mapper {

bool Contains(clang::ASTContext &ctx, clang::QualType qual_type) {
  return RuleRegistry::Search(ctx, qual_type).first != nullptr;
}

bool Contains(clang::ASTContext &ctx, const clang::Expr *expr) {
  return RuleRegistry::Search(ctx, expr).first != nullptr;
}

bool IsRefExpr(clang::ASTContext &ctx, const clang::Expr *expr) {
  const auto *rule = RuleRegistry::GetExprRule(ctx, expr);
  return rule && rule->refExprOperand();
}

std::string MapFunctionName(clang::ASTContext &ctx,
                            const clang::FunctionDecl *decl) {
  assert(decl);
  if (!IsUserDefinedDecl(decl) && RuleRegistry::HasExprRule(decl)) {
    return std::format("libcc2rs::{}_{}", decl->getNameAsString(),
                       RuleRegistry::CurrentModel() == Model::kRefCount
                           ? "refcount"
                           : "unsafe");
  }
  return GetNamedDeclAsString(decl->getCanonicalDecl());
}

std::string Map(clang::ASTContext &ctx, clang::QualType qual_type) {
  auto rule = RuleRegistry::Search(ctx, qual_type).first;
  return rule ? rule->type_info.type : std::string();
}

std::string Map(Converter &converter, clang::QualType qual_type) {
  auto [rule, subs] =
      RuleRegistry::Search(converter.GetASTContext(), qual_type);
  if (!rule) {
    return {};
  }
  const auto *type = &rule->type_info.type;
  if (!rule->defaulted.empty()) {
    auto defaulted = RuleRegistry::GetDefaultedGenerics(
        converter.GetASTContext(), qual_type);
    for (const auto &without : rule->defaulted) {
      if (!llvm::all_of(without.generics, [&](unsigned n) {
            return llvm::is_contained(defaulted, n);
          })) {
        break;
      }
      type = &without.type;
    }
  }
  return Matcher::InstantiateTgt(converter, subs, *type);
}

std::optional<TranslationRule::Elems> Elems(Converter &converter,
                                            clang::QualType qual_type) {
  auto [rule, subs] =
      RuleRegistry::Search(converter.GetASTContext(), qual_type);
  if (!rule || !rule->type_info.elems) {
    return std::nullopt;
  }
  auto &elems = *rule->type_info.elems;
  return TranslationRule::Elems{
      elems.kind, Matcher::InstantiateTgt(converter, subs, elems.type)};
}

std::string MapInitializer(Converter &converter, clang::QualType qual_type) {
  auto [rule, subs] =
      RuleRegistry::Search(converter.GetASTContext(), qual_type);
  if (rule && !rule->initializer.empty()) {
    return converter.ConvertIRFragment(rule->initializer, subs, nullptr, {},
                                       nullptr);
  }
  return {};
}

std::string GetParamType(Converter &converter, const clang::Expr *expr,
                         unsigned index) {
  auto [rule, subs] = RuleRegistry::Search(converter.GetASTContext(), expr);
  return Matcher::InstantiateTgt(converter, subs, rule->params.at(index).type);
}

} // namespace cpp2rust::Mapper

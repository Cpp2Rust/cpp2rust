// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/Expr.h>
#include <clang/AST/Type.h>
#include <clang/Basic/SourceLocation.h>
#include <clang/Frontend/CompilerInstance.h>
#include <clang/Lex/Pragma.h>
#include <llvm/Support/JSON.h>

#include <filesystem>
#include <set>
#include <string>
#include <unordered_set>
#include <vector>

#include "converter/factory.h"
#include "converter/rules/registry.h"

namespace cpp2rust::RulesLoader {

inline constexpr const char *kPragmaName = "cpp2rust_rules";

inline constexpr const char *kAnyClassKey = "*";

inline constexpr const char *kAnyIteratorKey = "std/iterator_traits";

std::string ClassKey(const clang::NamedDecl *decl);

std::string MemberName(clang::DeclarationName name);

std::string MemberKey(const std::string &class_key, const std::string &name);

std::string ConstructorKey(const std::string &class_key);

std::string FunctionKey(const clang::FunctionDecl *decl);

std::string DeclKey(const clang::NamedDecl *decl);

std::string ExprKey(clang::ASTContext &ctx, const clang::Expr *expr);

std::string TypeKey(clang::QualType type);

llvm::json::Object ReadIndex(const std::filesystem::path &path);

class PragmaHandler : public clang::PragmaHandler {
public:
  PragmaHandler(clang::CompilerInstance &CI, Model model,
                std::vector<RuleRegistry::RequirementImpl> &impls)
      : clang::PragmaHandler(kPragmaName), CI_(CI), model_(model),
        impls_(impls) {}

  void HandlePragma(clang::Preprocessor &PP, clang::PragmaIntroducer introducer,
                    clang::Token &tok) override;

private:
  clang::CompilerInstance &CI_;
  Model model_;
  std::unordered_set<std::string> keys_;
  std::unordered_set<std::string> loaded_rules_;
  std::unordered_set<std::string> loaded_requirements_;
  std::set<std::vector<const void *>> instantiated_;
  std::vector<const clang::FunctionDecl *> instantiations_;
  std::vector<RuleRegistry::RequirementImpl> &impls_;
};

} // namespace cpp2rust::RulesLoader

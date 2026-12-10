#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/Decl.h>
#include <clang/AST/DeclTemplate.h>
#include <clang/AST/Expr.h>
#include <clang/AST/TemplateBase.h>
#include <clang/AST/Type.h>
#include <clang/Basic/Diagnostic.h>
#include <clang/Basic/SourceManager.h>
#include <clang/Sema/Sema.h>

#include <optional>
#include <vector>

namespace cpp2rust::RuleDecls {
class Trial {
public:
  explicit Trial(clang::Sema &sema)
      : diagnostics_(sema.getDiagnostics()),
        suppressed_(diagnostics_.getSuppressAllDiagnostics()),
        trap_(sema, /*ForValidityCheck=*/true) {
    diagnostics_.setSuppressAllDiagnostics(true);
  }

  ~Trial() { diagnostics_.setSuppressAllDiagnostics(suppressed_); }

  bool failed() const { return trap_.hasErrorOccurred(); }

private:
  clang::DiagnosticsEngine &diagnostics_;
  bool suppressed_;
  clang::Sema::SFINAETrap trap_;
};

const clang::Expr *SkipImplicit(const clang::Expr *expr);

const clang::Expr *GetReturned(const clang::FunctionDecl *rule);

const clang::Expr *GetMacroMemberBase(const clang::SourceManager &sm,
                                      const clang::MemberExpr *member);

std::optional<std::vector<clang::TemplateArgument>>
DeduceFromType(clang::Sema &sema, clang::TemplateParameterList *params,
               clang::QualType pattern, clang::QualType actual);

std::optional<std::vector<clang::TemplateArgument>>
DeduceFromArguments(clang::Sema &sema, clang::TemplateParameterList *params,
                    llvm::ArrayRef<clang::TemplateArgumentLoc> pattern,
                    llvm::ArrayRef<clang::TemplateArgument> actual);

std::optional<std::vector<clang::TemplateArgument>>
DeduceMemberType(clang::Sema &sema, const clang::TemplateDecl *rule,
                 clang::QualType pattern, clang::QualType use);

bool IsInternal(const clang::NamedDecl *decl);

clang::QualType PeelSugar(clang::ASTContext &ctx, clang::QualType type);

const clang::Type *GetSugar(clang::QualType type);

clang::QualType SkipInternalTypedefs(clang::ASTContext &ctx,
                                     clang::QualType use);

const clang::TypedefNameDecl *SpelledTypedef(clang::ASTContext &ctx,
                                             clang::QualType use);

// [iterator.traits]: std::iterator_traits<iterator>, or null when it declares
// no iterator_category, that is when iterator is not an iterator.
const clang::CXXRecordDecl *IteratorTraits(clang::Sema &sema,
                                           clang::QualType iterator,
                                           clang::SourceLocation loc);

inline constexpr llvm::StringRef kIteratorTraitsMembers[] = {
    "difference_type", "value_type", "pointer", "reference",
    "iterator_category"};

// The member type of std::iterator_traits named name.
clang::QualType IteratorTraitsMember(clang::Sema &sema,
                                     const clang::CXXRecordDecl *traits,
                                     llvm::StringRef name);

} // namespace cpp2rust::RuleDecls

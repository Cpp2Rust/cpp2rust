#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/Expr.h>
#include <clang/AST/Type.h>
#include <clang/Sema/Sema.h>

#include <string>
#include <unordered_map>
#include <unordered_set>
#include <vector>

#include "converter/factory.h"
#include "converter/rules/matcher.h"
#include "converter/translation_rule.h"

namespace cpp2rust::RuleRegistry {
struct ExprRuleDecl {
  const clang::NamedDecl *decl;
  TranslationRule::ExprRule rule;
};

struct TypeRuleDecl {
  const clang::NamedDecl *decl;
  TranslationRule::TypeRule rule;
};

struct RequirementImpl {
  clang::NamespaceDecl *trait;
  const clang::TemplateParameterList *params;
  std::vector<clang::QualType> types;
  std::vector<const clang::FunctionDecl *> methods;
  // The calls that forward their arguments to it.
  std::vector<const clang::Expr *> calls;
};

void Load(clang::Sema &sema, Model model);

Matcher::Match<TranslationRule::ExprRule> Search(clang::ASTContext &ctx,
                                                 const clang::Expr *expr);
Matcher::Match<TranslationRule::TypeRule> Search(clang::ASTContext &ctx,
                                                 clang::QualType qual_type);

std::vector<unsigned> GetDefaultedGenerics(clang::ASTContext &ctx,
                                           clang::QualType qual_type);

const TranslationRule::ExprRule *GetExprRule(clang::ASTContext &ctx,
                                             const clang::Expr *expr);

std::unordered_set<std::string>
GetBoundTraits(Model model, const std::string &dir, const std::string &name);

clang::QualType GetGenericType(clang::ASTContext &ctx, const clang::Expr *expr,
                               unsigned n);
clang::QualType GetGenericType(clang::ASTContext &ctx, clang::QualType type,
                               unsigned n);

clang::NamespaceDecl *GetRequirement(clang::ASTContext &ctx,
                                     llvm::StringRef trait);

clang::NamespaceDecl *GetEnclosingRequirement(const clang::Decl *decl);

clang::NamespaceDecl *GetConcept(clang::ASTContext &ctx, llvm::StringRef trait);

clang::NamespaceDecl *GetEnclosingConcept(const clang::Decl *decl);

clang::NamespaceDecl *GetOptionalClauses(clang::NamespaceDecl *requirement);

std::vector<clang::QualType>
GetRequirementTypes(const clang::FunctionDecl *method);

bool HasExprRule(const clang::FunctionDecl *decl);
bool IsLibcPassthrough(clang::ASTContext &ctx, const clang::Expr *expr);
bool ReturnsPointer(clang::ASTContext &ctx, const clang::Expr *expr);
bool ReturnsReference(const clang::Expr *expr);

// Whether the rule of expr constructs its result in storage, through ret.
bool ReturnsInSlot(clang::ASTContext &ctx, const clang::Expr *expr);

const std::vector<std::string> *
GetMappedTypeTraits(const clang::CXXRecordDecl *record);

std::vector<clang::Expr *> GetRuleArgs(clang::ASTContext &ctx,
                                       clang::Expr *expr, clang::Expr **args,
                                       unsigned num_args);

clang::QualType GetReferenceReturnedByReference(const clang::Expr *expr);
// The argument of expr, a call, that its rule returns a reference to, or to an
// element of, which element is then set to.
clang::Expr *GetReferencedArg(clang::ASTContext &ctx, const clang::Expr *expr,
                              bool *element = nullptr);
// The argument of expr, a call, that its rule returns a reference to, after
// computing something else, e.g., the receiver of std::string::append.
clang::Expr *GetReturnedArg(clang::ASTContext &ctx, const clang::Expr *expr);
bool ParamBindsReference(clang::ASTContext &ctx, const clang::Expr *expr,
                         unsigned index);

bool ParamIsParameterObject(clang::ASTContext &ctx, const clang::Expr *expr,
                            unsigned index);

// Whether argument index of expr is passed as the object that C++ passes a
// reference to.
bool PassesObject(clang::ASTContext &ctx, const clang::Expr *expr,
                  unsigned index);

// Whether the rule of expr returns the object that C++ returns a reference to.
bool ReturnsObject(clang::ASTContext &ctx, const clang::Expr *expr);

// Tells that the object that call returns a reference to is only read, before
// the rule of call is first used.
void SetOnlyRead(const clang::Expr *call);

// Whether init constructs an object with a rule that only needs access to it.
bool ConstructsWithAccess(clang::ASTContext &ctx, const clang::Expr *init);

// Tells that no pointer is made to var, a local object, which rules that only
// need access to it then borrow, before they are converted.
void SetBorrowed(const clang::VarDecl *var);
bool IsBorrowed(const clang::VarDecl *var);

// Whether argument index of expr is a borrow of a local variable.
bool BorrowsArg(clang::ASTContext &ctx, const clang::Expr *expr,
                unsigned index);

std::optional<TranslationRule::ReferenceMarker>
GetParamReferenceMarker(clang::ASTContext &ctx, const clang::Expr *expr,
                        unsigned index);

bool ParamIsPointer(clang::ASTContext &ctx, const clang::Expr *expr,
                    unsigned index);

bool ParamTakesPointerValue(const clang::Expr *expr, unsigned index);

clang::Expr *BuildParamConversion(clang::ASTContext &ctx,
                                  const clang::Expr *expr, unsigned index,
                                  clang::Expr *arg);

// The new expression that impl consists of, if any.
const clang::CXXNewExpr *GetInPlaceConstruction(const RequirementImpl &impl);

// The implementation that call forwards its arguments to, if any.
const RequirementImpl *
GetForwardedTo(llvm::ArrayRef<RequirementImpl> requirements,
               const clang::Expr *call);

// The object that impl constructs from args, which call forwards to it, if the
// call can be passed the object instead, as C++ code can't tell the difference.
clang::Expr *BuildForwardedObject(clang::ASTContext &ctx,
                                  const RequirementImpl &impl,
                                  const clang::Expr *call,
                                  llvm::ArrayRef<clang::Expr *> args);

bool MapsToPointer(clang::ASTContext &ctx, clang::QualType qual_type);
bool MapsToRefcountPointer(clang::ASTContext &ctx, clang::QualType qual_type);

} // namespace cpp2rust::RuleRegistry

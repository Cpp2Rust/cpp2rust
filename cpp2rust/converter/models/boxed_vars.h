#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/Expr.h>
#include <llvm/ADT/STLFunctionalExtras.h>

#include <unordered_set>

#include "converter/rules/registry.h"

namespace cpp2rust {
// The local variables and parameters that must be stored in a Value, as
// pointers to them are made: their address is taken, either explicitly with &
// or by binding a reference to them, e.g., when they are passed by reference
// to a function, or captured by a lambda. Any use that doesn't just read or
// write the value of a variable is taken to make a pointer to it.
//
// Only scalars, arrays, user-defined structs, vectors and iterators translated
// to pointers are stored directly, and the objects that rules only need access
// to; other variables are always boxed.
class BoxedVars {
public:
  BoxedVars(clang::ASTContext &ctx,
            llvm::ArrayRef<RuleRegistry::RequirementImpl> requirements);

  bool contains(const clang::VarDecl *decl) const;

private:
  clang::ASTContext &ctx_;
  std::unordered_set<const clang::VarDecl *> address_taken_;
  std::unordered_set<const clang::VarDecl *> range_iterators_;
};

// The object that expr, a field or element of it, is stored in, if it is
// accessed without making a pointer to the object, or nullptr otherwise.
const clang::Expr *GetEnclosingObject(const clang::Expr *expr);

// Whether evaluating expr may have side effects. Calls translated by rules
// have none if they are to const methods or only compute a place, like
// std::vector::operator[].
bool MayHaveSideEffects(clang::ASTContext &ctx, const clang::Expr *expr);

// Whether writing to the object that lhs, an lvalue, designates may change
// the object that evaluating lhs again designates, as it may write a value
// that evaluating lhs reads. If read is given, only reads of variables for
// which it holds are considered. pointed_to tells whether pointers to a
// variable may be made.
bool WriteMayMovePlace(
    clang::ASTContext &ctx, const clang::Expr *lhs,
    llvm::function_ref<bool(const clang::VarDecl *)> pointed_to,
    llvm::function_ref<bool(const clang::VarDecl *)> read = nullptr);

// Whether evaluating expr may write to the object that lhs, an lvalue,
// designates or to a value that evaluating lhs reads.
bool MayWriteToPlace(
    clang::ASTContext &ctx, const clang::Expr *expr, const clang::Expr *lhs,
    llvm::function_ref<bool(const clang::VarDecl *)> pointed_to);

// Whether evaluating expr may access an object stored in the same Value as
// the object that lhs, an lvalue, designates: the variable that lhs designates
// an object in, if it is known, or else any variable for which boxed holds,
// as the object is reached through a pointer. Only variables for which boxed
// holds are stored in Values.
bool MayAccessSameValue(clang::ASTContext &ctx, const clang::Expr *expr,
                        const clang::Expr *lhs,
                        llvm::function_ref<bool(const clang::VarDecl *)> boxed);

// The reads of the value of variables in a returned expression that are the
// only reference to their variable in it. As the variables die on return,
// these reads can move the value instead of copying it. Excluded are the
// reads that may be translated more than once, or in a loop, such as the
// arguments of calls translated by rules.
std::unordered_set<const clang::DeclRefExpr *>
FindMovableReads(clang::ASTContext &ctx, clang::Expr *expr);
} // namespace cpp2rust

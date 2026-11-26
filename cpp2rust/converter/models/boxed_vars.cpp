// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/models/boxed_vars.h"

#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/AST/StmtVisitor.h>
#include <clang/Basic/SourceManager.h>

#include <algorithm>
#include <unordered_map>
#include <vector>

#include "converter/converter_lib.h"
#include "converter/mapper.h"
#include "converter/rules/registry.h"

namespace cpp2rust {
namespace {
// Whether type is translated to a Vec whose elements are not in Values:
// std::vector and std::string of scalars or user-defined structs.
bool IsFlatVec(clang::QualType type) {
  auto *record =
      clang::dyn_cast_or_null<clang::ClassTemplateSpecializationDecl>(
          type->getAsCXXRecordDecl());
  if (!record || !record->isInStdNamespace() ||
      (record->getName() != "vector" && record->getName() != "basic_string")) {
    return false;
  }
  auto element = record->getTemplateArgs()[0].getAsType();
  return element->isScalarType() ||
         (element->isStructureOrClassType() &&
          IsUserDefinedDecl(element->getAsRecordDecl()));
}

// Whether decl may be stored without a Value, if its address is not taken:
// scalars, arrays of non-arrays, user-defined structs, unique_ptrs, vectors
// and iterators translated to pointers, unless they have a destructor, which
// is called with a pointer to them.
bool CanUnbox(clang::ASTContext &ctx, const clang::VarDecl *decl) {
  auto type = decl->getType();
  if (IsFlatVec(type)) {
    // Vectors are flat Vecs.
  } else if (type->isConstantArrayType()) {
    if (type->getAsArrayTypeUnsafe()->getElementType()->isArrayType()) {
      return false;
    }
  } else if (type->isStructureOrClassType()) {
    if ((!IsUserDefinedDecl(type->getAsRecordDecl()) && !IsUniquePtr(type) &&
         !RuleRegistry::MapsToRefcountPointer(ctx, type)) ||
        TypeNeedsDestruction(type)) {
      return false;
    }
  } else if (!type->isScalarType()) {
    return false;
  }
  return (decl->isLocalVarDecl() || clang::isa<clang::ParmVarDecl>(decl)) &&
         !IsGlobalVar(decl) && !decl->isInitCapture() &&
         !clang::isa<clang::DecompositionDecl>(decl) &&
         !IsVaListType(decl->getType());
}

template <typename E> E *IgnoreNoOpCasts(E *expr) {
  while (auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(expr)) {
    if (cast->getCastKind() != clang::CK_NoOp) {
      break;
    }
    expr = cast->getSubExpr();
  }
  return expr;
}

// The object copied by a trivial copy or move constructor, which copies its
// value, like an lvalue-to-rvalue conversion in C, unless it is translated to
// a call to the constructor.
clang::Expr *GetTrivialCopySource(clang::CXXConstructExpr *expr) {
  auto *ctor = expr->getConstructor();
  if (!ctor->isCopyOrMoveConstructor() || !ctor->isTrivial() ||
      IsConvertibleCopyOrMoveConstructor(ctor)) {
    return nullptr;
  }
  return IgnoreNoOpCasts(expr->getArg(0));
}

// Whether expr is a call to a trivial copy or move assignment operator, which
// assigns the value of its right operand, like a built-in assignment, unless
// it is translated to a call to the operator.
bool IsTrivialAssignment(clang::CXXOperatorCallExpr *expr) {
  auto *method =
      clang::dyn_cast_or_null<clang::CXXMethodDecl>(expr->getDirectCallee());
  return method &&
         (method->isCopyAssignmentOperator() ||
          method->isMoveAssignmentOperator()) &&
         method->isTrivial() && !IsUserOperatorCall(expr);
}

} // namespace

const clang::Expr *GetEnclosingObject(const clang::Expr *expr) {
  // A union member is accessed through a pointer to the union.
  if (auto *member = clang::dyn_cast<clang::MemberExpr>(expr)) {
    auto *field = clang::dyn_cast<clang::FieldDecl>(member->getMemberDecl());
    return !member->isArrow() && field && !field->getParent()->isUnion()
               ? member->getBase()
               : nullptr;
  }
  if (auto *subscript = clang::dyn_cast<clang::ArraySubscriptExpr>(expr)) {
    auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(subscript->getBase());
    return cast && cast->getCastKind() == clang::CK_ArrayToPointerDecay
               ? cast->getSubExpr()
               : nullptr;
  }
  if (auto *op = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
      op && op->getOperator() == clang::OO_Subscript) {
    auto *vec = IgnoreNoOpCasts(op->getArg(0));
    return IsFlatVec(vec->getType()) ? vec : nullptr;
  }
  return nullptr;
}

namespace {
// Statements are visited before their children, so the uses of a variable
// that only access its value are recorded before the variable is reached.
class AddressTakenVisitor
    : public clang::RecursiveASTVisitor<AddressTakenVisitor> {
public:
  AddressTakenVisitor(clang::ASTContext &ctx,
                      std::unordered_set<const clang::VarDecl *> &vars,
                      std::unordered_set<const clang::VarDecl *> &iterators)
      : ctx_(ctx), address_taken_(vars), range_iterators_(iterators) {}

  bool VisitCXXForRangeStmt(clang::CXXForRangeStmt *stmt) {
    if (auto *begin = stmt->getBeginStmt()) {
      range_iterators_.insert(
          clang::cast<clang::VarDecl>(begin->getSingleDecl()));
    }
    AddDiscardedUse(stmt->getBody());
    return true;
  }

  bool shouldVisitTemplateInstantiations() const { return true; }

  bool TraverseDecl(clang::Decl *decl) {
    if (decl && !llvm::isa<clang::TranslationUnitDecl>(decl) &&
        ctx_.getSourceManager().isInSystemHeader(decl->getLocation())) {
      return true;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  // Only the semantic form of an initializer list is converted, in which the
  // values of variables are read through lvalue-to-rvalue conversions.
  bool TraverseInitListExpr(clang::InitListExpr *expr,
                            DataRecursionQueue *queue = nullptr) {
    return TraverseSynOrSemInitListExpr(
        expr->isSemanticForm() ? expr : expr->getSemanticForm(), queue);
  }

  bool TraverseDecltypeTypeLoc(clang::DecltypeTypeLoc, bool) { return true; }

  bool TraverseDecltypeType(clang::DecltypeType *, bool) { return true; }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    if (!value_uses_.contains(expr)) {
      AddressTaken(expr->getDecl());
    }
    return true;
  }

  bool VisitImplicitCastExpr(clang::ImplicitCastExpr *expr) {
    if (expr->getCastKind() == clang::CK_LValueToRValue) {
      AddValueUse(expr->getSubExpr());
    }
    return true;
  }

  bool VisitExplicitCastExpr(clang::ExplicitCastExpr *expr) {
    if (expr->getCastKind() == clang::CK_ToVoid) {
      AddValueUse(expr->getSubExpr());
    }
    return true;
  }

  bool VisitCXXConstructExpr(clang::CXXConstructExpr *expr) {
    if (auto *source = GetTrivialCopySource(expr)) {
      AddValueUse(source);
    }
    if (!expr->isElidable()) {
      AddRuleArgs(expr, expr->getArgs(), expr->getNumArgs());
    }
    return true;
  }

  bool VisitCallExpr(clang::CallExpr *expr) {
    if (IsTransparentStdCall(ctx_, expr)) {
      return true;
    }
    AddRuleArgs(expr, expr->getArgs(), expr->getNumArgs());
    return true;
  }

  bool VisitCXXOperatorCallExpr(clang::CXXOperatorCallExpr *expr) {
    if (IsTrivialAssignment(expr)) {
      AddValueUse(expr->getArg(0), /*write=*/true);
      AddValueUse(IgnoreNoOpCasts(expr->getArg(1)));
    }
    return true;
  }

  bool VisitBinaryOperator(clang::BinaryOperator *expr) {
    if (expr->isAssignmentOp() && expr->isPRValue()) {
      AddValueUse(expr->getLHS(), /*write=*/true);
    }
    if (expr->getOpcode() == clang::BO_Comma) {
      AddDiscardedUse(expr->getLHS());
    }
    return true;
  }

  bool VisitCompoundStmt(clang::CompoundStmt *stmt) {
    for (auto *child : stmt->body()) {
      AddDiscardedUse(child);
    }
    return true;
  }

  bool VisitForStmt(clang::ForStmt *stmt) {
    AddDiscardedUse(stmt->getInit());
    AddDiscardedUse(stmt->getInc());
    AddDiscardedUse(stmt->getBody());
    return true;
  }

  bool VisitWhileStmt(clang::WhileStmt *stmt) {
    AddDiscardedUse(stmt->getBody());
    return true;
  }

  bool VisitDoStmt(clang::DoStmt *stmt) {
    AddDiscardedUse(stmt->getBody());
    return true;
  }

  bool VisitIfStmt(clang::IfStmt *stmt) {
    AddDiscardedUse(stmt->getThen());
    AddDiscardedUse(stmt->getElse());
    return true;
  }

  bool VisitSwitchCase(clang::SwitchCase *stmt) {
    AddDiscardedUse(stmt->getSubStmt());
    return true;
  }

  bool VisitLabelStmt(clang::LabelStmt *stmt) {
    AddDiscardedUse(stmt->getSubStmt());
    return true;
  }

  bool VisitUnaryOperator(clang::UnaryOperator *expr) {
    if (expr->isIncrementDecrementOp() &&
        (expr->isPostfix() || expr->isPRValue())) {
      AddValueUse(expr->getSubExpr(), /*write=*/true);
    }
    return true;
  }

  bool VisitUnaryExprOrTypeTraitExpr(clang::UnaryExprOrTypeTraitExpr *expr) {
    if (!expr->isArgumentType()) {
      AddValueUse(expr->getArgumentExpr());
    }
    return true;
  }

  bool VisitLambdaExpr(clang::LambdaExpr *expr) {
    for (const auto &capture : expr->captures()) {
      if (capture.capturesVariable()) {
        AddressTaken(capture.getCapturedVar());
      }
    }
    if (expr->getLambdaClass()->isGenericLambda()) {
      ForEachLambdaCallOperator(
          expr->getLambdaClass(),
          [&](clang::CXXMethodDecl *op) { TraverseDecl(op); });
    }
    return true;
  }

private:
  // Follow only the object whose address a bound lvalue needs, not the
  // operands that merely compute that address.
  class AddressUseVisitor : public clang::ConstStmtVisitor<AddressUseVisitor> {
  public:
    explicit AddressUseVisitor(AddressTakenVisitor &owner) : owner_(owner) {}

    void Traverse(const clang::Expr *expr) {
      Visit(expr->IgnoreParenImpCasts());
    }

    void VisitDeclRefExpr(const clang::DeclRefExpr *expr) {
      owner_.AddressTaken(expr->getDecl());
    }

    void VisitExpr(const clang::Expr *expr) {
      if (auto *object = GetEnclosingObject(expr)) {
        Traverse(object);
      }
    }

    void VisitCallExpr(const clang::CallExpr *expr) {
      if (IsTransparentStdCall(owner_.ctx_, expr)) {
        Traverse(expr->getArg(0));
      } else if (auto *arg =
                     RuleRegistry::GetReferencedArg(owner_.ctx_, expr)) {
        Traverse(arg);
      } else {
        VisitExpr(expr);
      }
    }

    void VisitCastExpr(const clang::CastExpr *expr) {
      if (expr->isGLValue()) {
        Traverse(expr->getSubExpr());
      }
    }

    void VisitUnaryOperator(const clang::UnaryOperator *expr) {
      if (expr->isIncrementDecrementOp()) {
        Traverse(expr->getSubExpr());
      }
    }

    void VisitBinaryOperator(const clang::BinaryOperator *expr) {
      if (expr->isAssignmentOp()) {
        Traverse(expr->getLHS());
      } else if (expr->isCommaOp()) {
        Traverse(expr->getRHS());
      }
    }

    void VisitConditionalOperator(const clang::ConditionalOperator *expr) {
      Traverse(expr->getTrueExpr());
      Traverse(expr->getFalseExpr());
    }

  private:
    AddressTakenVisitor &owner_;
  };

  // The arguments of a call translated by a rule are passed by value or
  // borrowed, unless the rule takes a pointer to them, other than to a
  // temporary copy of them, or they are bound to references. A pointer
  // parameter receives the value of an argument that is itself translated to a
  // pointer, unless the rule binds a reference to that argument.
  void AddRuleArgs(clang::Expr *expr, clang::Expr **args, unsigned num_args) {
    auto *rule = RuleRegistry::GetExprRule(ctx_, expr);
    if (!rule) {
      return;
    }
    auto all_args = BuildUnifiedArgs(expr, args, num_args);
    auto bound = rule->argsToBind(ctx_, expr, all_args);
    // The use of the argument that the rule returns a reference to is that of
    // the reference.
    auto *referenced = RuleRegistry::GetReferencedArg(ctx_, expr);
    for (unsigned i = 0; i < all_args.size(); ++i) {
      if (bound[i]) {
        if (all_args[i]->isGLValue()) {
          AddressUseVisitor(*this).Traverse(all_args[i]);
        }
        continue;
      }
      // Unbound variadic arguments are not considered.
      if (i >= rule->params.size()) {
        continue;
      }
      auto *arg = IgnoreNoOpCasts(all_args[i]);
      if (auto *init = RuleRegistry::BuildParamConversion(ctx_, expr, i, arg)) {
        TraverseStmt(init);
        continue;
      }
      auto *record = arg->getType()->getAsRecordDecl();
      if (TranslationRule::AnyFragment(
              rule->body, [&](const TranslationRule::BodyFragment &fragment) {
                auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(
                    &fragment);
                return ph && ph->n == i &&
                       ((ph->access == TranslationRule::Access::kMove &&
                         MovesFromArg(expr, i, all_args[i])) ||
                        (record && HasMoveFromConstructor(record) &&
                         MovesRuleArg(expr, i, all_args[i], ph->access)));
              })) {
        continue;
      }
      if (all_args[i] != referenced &&
          (!rule->takesAddress(ctx_, expr, i, arg) ||
           rule->takesTemporaryAddress(ctx_, expr, i, arg))) {
        AddValueUse(arg);
      }
    }
  }

  // An element of an array or vector, or a field of a struct, is accessed
  // without making a pointer to it.
  void AddValueUse(const clang::Expr *expr, bool write = false) {
    expr =
        IgnoreNoOpCasts(IgnoreTransparentStdCall(ctx_, expr)->IgnoreParens());
    if (auto *op = clang::dyn_cast<clang::UnaryOperator>(expr);
        op && op->isPrefix() && op->isIncrementDecrementOp()) {
      AddValueUse(op->getSubExpr(), /*write=*/true);
      return;
    }
    // The value of a conditional lvalue is the value of either operand; it is
    // written through a pointer to the operand.
    if (auto *cond = clang::dyn_cast<clang::ConditionalOperator>(expr)) {
      if (!write) {
        AddValueUse(cond->getTrueExpr());
        AddValueUse(cond->getFalseExpr());
      }
    } else if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(expr)) {
      value_uses_.insert(ref);
    } else if (auto *assign = clang::dyn_cast<clang::BinaryOperator>(expr);
               assign && assign->isAssignmentOp() && !write) {
      AddValueUse(assign->getLHS(), /*write=*/true);
    } else if (bool element; auto *arg = RuleRegistry::GetReferencedArg(
                                 ctx_, expr, &element)) {
      // The reference that a rule returns to its argument, or to an element
      // of it, is the argument, or the element of it, in place.
      auto *call = clang::cast<clang::CallExpr>(expr);
      if (!write || !element ||
          llvm::none_of(call->arguments(), [&](const clang::Expr *other) {
            return other != arg && ReferToCommonVar(arg, other);
          })) {
        AddValueUse(arg, write);
      }
    } else if (auto *object = GetEnclosingObject(expr)) {
      // Rust doesn't let the index of an element that is written to read the
      // vector, as the vector is borrowed mutably first.
      auto *op = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
      if (!write || !op || !ReferToCommonVar(object, op->getArg(1))) {
        AddValueUse(object, write);
      }
    }
  }

  void AddDiscardedUse(clang::Stmt *stmt) {
    auto *expr = clang::dyn_cast_or_null<clang::Expr>(stmt);
    if (!expr) {
      return;
    }
    expr = expr->IgnoreParens();
    if (auto *cleanups = clang::dyn_cast<clang::ExprWithCleanups>(expr)) {
      expr = cleanups->getSubExpr()->IgnoreParens();
    }
    if (auto *op = clang::dyn_cast<clang::UnaryOperator>(expr);
        op && op->isIncrementDecrementOp()) {
      AddValueUse(op->getSubExpr(), /*write=*/true);
    } else if (RuleRegistry::GetReferencedArg(ctx_, expr)) {
      AddValueUse(expr);
    } else if (auto *comma = clang::dyn_cast<clang::BinaryOperator>(expr);
               comma && comma->getOpcode() == clang::BO_Comma) {
      AddDiscardedUse(comma->getRHS());
    }

    auto *binary = clang::dyn_cast<clang::BinaryOperator>(expr);
    if (!binary) {
      return;
    }
    if (binary->getOpcode() == clang::BO_Comma) {
      AddDiscardedUse(binary->getRHS());
    } else if (binary->isAssignmentOp()) {
      AddValueUse(binary->getLHS(), /*write=*/true);
    }
  }

  void AddressTaken(const clang::ValueDecl *decl) {
    if (!IsUserDefinedDecl(decl)) {
      return;
    }
    if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
        var && CanUnbox(ctx_, var)) {
      address_taken_.insert(var);
    }
  }

  clang::ASTContext &ctx_;
  std::unordered_set<const clang::VarDecl *> &address_taken_;
  std::unordered_set<const clang::VarDecl *> &range_iterators_;
  // The references to variables that only access their value.
  std::unordered_set<const clang::DeclRefExpr *> value_uses_;
};
} // namespace

BoxedVars::BoxedVars(clang::ASTContext &ctx)
    : BoxedVars(ctx, ctx.getTranslationUnitDecl()) {}

BoxedVars::BoxedVars(clang::ASTContext &ctx, clang::Decl *scope) : ctx_(ctx) {
  AddressTakenVisitor(ctx, address_taken_, range_iterators_)
      .TraverseDecl(scope);
}

bool BoxedVars::contains(const clang::VarDecl *decl) const {
  return !range_iterators_.contains(decl) &&
         (!CanUnbox(ctx_, decl) || address_taken_.contains(decl));
}

namespace {
class MovableReadsVisitor
    : public clang::RecursiveASTVisitor<MovableReadsVisitor> {
public:
  explicit MovableReadsVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitTemplateInstantiations() const { return true; }

  std::unordered_set<const clang::DeclRefExpr *> Find(clang::Expr *expr) {
    TraverseStmt(expr);
    std::unordered_set<const clang::DeclRefExpr *> movable;
    for (auto *read : reads_) {
      if (refs_[read->getDecl()] == 1) {
        movable.insert(read);
      }
    }
    return movable;
  }

  bool dataTraverseStmtPre(clang::Stmt *stmt) {
    excluded_ += IsExcluded(stmt);
    return true;
  }

  bool dataTraverseStmtPost(clang::Stmt *stmt) {
    excluded_ -= IsExcluded(stmt);
    return true;
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    ++refs_[expr->getDecl()];
    return true;
  }

  bool VisitImplicitCastExpr(clang::ImplicitCastExpr *expr) {
    if (expr->getCastKind() == clang::CK_LValueToRValue) {
      AddRead(expr->getSubExpr());
    }
    return true;
  }

  bool VisitCXXConstructExpr(clang::CXXConstructExpr *expr) {
    if (auto *source = GetTrivialCopySource(expr)) {
      AddRead(source);
    }
    return true;
  }

private:
  void AddRead(clang::Expr *expr) {
    if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(expr->IgnoreParens());
        ref && excluded_ == 0) {
      reads_.push_back(ref);
    }
  }

  // Whether the reads in stmt may be translated more than once, or evaluated
  // more than once, e.g., in a loop or in a closure.
  bool IsExcluded(clang::Stmt *stmt) const {
    if (auto *call = clang::dyn_cast<clang::CallExpr>(stmt)) {
      return Mapper::Contains(ctx_, call->getCallee());
    }
    if (auto *construct = clang::dyn_cast<clang::CXXConstructExpr>(stmt)) {
      return !GetTrivialCopySource(construct);
    }
    return clang::isa<clang::CXXNewExpr, clang::StmtExpr, clang::LambdaExpr,
                      clang::BinaryConditionalOperator>(stmt);
  }

  clang::ASTContext &ctx_;
  unsigned excluded_ = 0;
  std::unordered_map<const clang::ValueDecl *, unsigned> refs_;
  std::vector<const clang::DeclRefExpr *> reads_;
};
} // namespace

std::unordered_set<const clang::DeclRefExpr *>
FindMovableReads(clang::ASTContext &ctx, clang::Expr *expr) {
  return MovableReadsVisitor(ctx).Find(expr);
}
} // namespace cpp2rust

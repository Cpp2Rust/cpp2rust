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
#include "converter/rules/decls.h"
#include "converter/rules/registry.h"

namespace cpp2rust {
namespace {
// Whether decl is a local object that is constructed by a rule that only needs
// access to it, e.g., a std::vector.
bool IsConstructedWithAccess(clang::ASTContext &ctx,
                             const clang::VarDecl *decl) {
  return decl->isLocalVarDecl() && decl->hasLocalStorage() && decl->hasInit() &&
         !clang::isa<clang::DecompositionDecl>(decl) &&
         decl->getType()->isRecordType() &&
         RuleRegistry::ConstructsWithAccess(ctx, decl->getInit()) &&
         !ReferencesVar(decl->getInit(), decl);
}

// Whether decl may be stored without a Value, if its address is not taken:
// scalars, arrays of non-arrays, user-defined structs, and iterators
// translated to pointers, unless they have a destructor, which is called with
// a pointer to them, and objects that rules only need access to.
bool CanUnbox(clang::ASTContext &ctx, const clang::VarDecl *decl) {
  if (IsConstructedWithAccess(ctx, decl)) {
    return true;
  }
  auto type = GetConvertedVarType(decl);
  if (TypeNeedsDestruction(type)) {
    return false;
  }
  if (type->isConstantArrayType()) {
    if (type->getAsArrayTypeUnsafe()->getElementType()->isArrayType()) {
      return false;
    }
  } else if (type->isStructureOrClassType()) {
    if (!IsUserDefinedDecl(type->getAsRecordDecl()) &&
        !RuleRegistry::MapsToRefcountPointer(ctx, type)) {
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

// An object is also translated to itself when a member of its base class is
// used, e.g., std::vector::get_allocator in libstdc++.
template <typename E> E *IgnoreNoOpCasts(E *expr) {
  while (auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(expr)) {
    if (cast->getCastKind() != clang::CK_NoOp &&
        cast->getCastKind() != clang::CK_UncheckedDerivedToBase) {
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
                      std::unordered_set<const clang::VarDecl *> &iterators,
                      std::vector<const clang::VarDecl *> &objects,
                      llvm::ArrayRef<RuleRegistry::RequirementImpl> reqs)
      : ctx_(ctx), address_taken_(vars), range_iterators_(iterators),
        objects_(objects), requirements_(reqs) {}

  bool VisitCXXForRangeStmt(clang::CXXForRangeStmt *stmt) {
    for (auto *iterator : {stmt->getBeginStmt(), stmt->getEndStmt()}) {
      if (iterator) {
        range_iterators_.insert(
            clang::cast<clang::VarDecl>(iterator->getSingleDecl()));
      }
    }
    auto *range =
        clang::cast<clang::VarDecl>(stmt->getRangeStmt()->getSingleDecl());
    if (IsAliasOfInit(ctx_, range) && BorrowsRange(stmt->getBeginStmt()) &&
        BorrowsRange(stmt->getEndStmt())) {
      AddValueUse(range->getInit());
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

  // The bound of an array is a constant, so the variables in it aren't used.
  bool TraverseConstantArrayTypeLoc(clang::ConstantArrayTypeLoc loc, bool) {
    return TraverseTypeLoc(loc.getElementLoc());
  }

  bool TraverseDecltypeTypeLoc(clang::DecltypeTypeLoc, bool) { return true; }

  bool TraverseDecltypeType(clang::DecltypeType *, bool) { return true; }

  bool VisitVarDecl(clang::VarDecl *decl) {
    if (IsConstructedWithAccess(ctx_, decl)) {
      objects_.push_back(decl);
    } else if (decl->isLocalVarDecl() && decl->hasInit() &&
               BuildsInStorage(decl->getInit())) {
      AddressTaken(decl);
    }
    return true;
  }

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
    bool hoists_decls = CompoundHasTopLevelLabel(stmt);
    for (auto *child : stmt->body()) {
      AddDiscardedUse(child);
      // Objects declared before others are constructed are assigned later.
      if (auto *decls = clang::dyn_cast<clang::DeclStmt>(child);
          decls && hoists_decls) {
        for (auto *decl : decls->decls()) {
          if (auto *var = clang::dyn_cast<clang::VarDecl>(decl)) {
            AddressTaken(var);
          }
        }
      }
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
    if (expr->isIncrementDecrementOp()) {
      if (expr->getSubExpr()->getType()->isScalarType()) {
        AddValueUse(expr->getSubExpr(), /*write=*/true);
      } else {
        AddressUseVisitor(*this).Traverse(expr->getSubExpr());
      }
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
    auto all_args = RuleRegistry::GetRuleArgs(ctx_, expr, args, num_args);
    auto bound = rule->argsToBind(ctx_, expr, all_args,
                                  /*temporaries_in_place=*/false);
    // The use of the argument that the rule returns a reference to is that of
    // the reference.
    auto *referenced = RuleRegistry::GetReferencedArg(ctx_, expr);
    auto evaluated = all_args;
    // The object that forwarded arguments construct is built from their values.
    if (auto *impl = RuleRegistry::GetForwardedTo(requirements_, expr)) {
      if (auto *object = RuleRegistry::BuildForwardedObject(
              ctx_, *impl, expr,
              llvm::ArrayRef(all_args).drop_front(rule->params.size()))) {
        TraverseStmt(object);
        all_args.resize(rule->params.size());
      }
    }
    for (unsigned i = 0; i < all_args.size(); ++i) {
      // A glvalue argument is bound to a reference.
      if (bound[i] || i >= rule->params.size()) {
        if (all_args[i]->isGLValue()) {
          AddressUseVisitor(*this).Traverse(all_args[i]);
        }
        continue;
      }
      auto *arg = IgnoreNoOpCasts(all_args[i]);
      if (auto *init = RuleRegistry::BuildParamConversion(ctx_, expr, i, arg)) {
        TraverseStmt(init);
        continue;
      }
      if (rule->params[i].accepts_pointer) {
        if (all_args[i] != referenced &&
            CanBorrowArg(expr, *rule, evaluated, i)) {
          AddValueUse(arg, /*write=*/true);
        }
        continue;
      }
      // The object that a conditional selects is borrowed through a pointer.
      if (clang::isa<clang::ConditionalOperator>(arg->IgnoreParens()) &&
          arg->isLValue() && rule->params[i].type.starts_with('&')) {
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

  // Whether stmt declares an iterator returned by a rule that borrows the
  // range, e.g., that of std::vector::begin.
  bool BorrowsRange(const clang::DeclStmt *stmt) {
    if (!stmt) {
      return false;
    }
    auto *init = RuleDecls::SkipImplicit(
        clang::cast<clang::VarDecl>(stmt->getSingleDecl())->getInit());
    auto *call = clang::dyn_cast<clang::CXXMemberCallExpr>(init);
    auto *rule = call ? RuleRegistry::GetExprRule(ctx_, call) : nullptr;
    return rule && !rule->takesAddress(ctx_, call, 0,
                                       call->getImplicitObjectArgument());
  }

  // Whether argument i can stay borrowed while the others are evaluated: those
  // that refer to it are evaluated first, unless they are objects, which the
  // rule may refer to.
  bool CanBorrowArg(clang::Expr *expr, const TranslationRule::ExprRule &rule,
                    llvm::ArrayRef<clang::Expr *> args, unsigned i) {
    for (unsigned j = 0; j < args.size(); ++j) {
      if (j != i && ReferToCommonVar(args[i], args[j]) &&
          (j >= rule.params.size() || args[j]->getType()->isRecordType() ||
           (args[j]->isGLValue() &&
            rule.takesAddress(ctx_, expr, j, args[j])))) {
        return false;
      }
    }
    return true;
  }

  // An element of an array or vector, or a field of a struct, is accessed
  // without making a pointer to it.
  void AddValueUse(const clang::Expr *expr, bool write = false) {
    expr =
        IgnoreNoOpCasts(IgnoreTransparentStdCall(ctx_, expr)->IgnoreParens());
    if (clang::isa<clang::CallExpr>(expr) && !write) {
      RuleRegistry::SetOnlyRead(expr);
    }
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
  std::vector<const clang::VarDecl *> &objects_;
  llvm::ArrayRef<RuleRegistry::RequirementImpl> requirements_;
  // The references to variables that only access their value.
  std::unordered_set<const clang::DeclRefExpr *> value_uses_;
};
} // namespace

BoxedVars::BoxedVars(clang::ASTContext &ctx,
                     llvm::ArrayRef<RuleRegistry::RequirementImpl> requirements)
    : ctx_(ctx) {
  std::vector<const clang::VarDecl *> objects;
  AddressTakenVisitor(ctx, address_taken_, range_iterators_, objects,
                      requirements)
      .TraverseDecl(ctx.getTranslationUnitDecl());
  for (auto *object : objects) {
    if (!contains(object)) {
      RuleRegistry::SetBorrowed(object);
    }
  }
}

bool BoxedVars::contains(const clang::VarDecl *decl) const {
  return range_iterators_.contains(decl) || !CanUnbox(ctx_, decl) ||
         address_taken_.contains(decl);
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

namespace {
// The object that an lvalue designates: a field or element, along path, of a
// variable, or of an object reached through a pointer, a reference or a call,
// if var is null. Elements are null in path. Without a type, it is any object,
// e.g., one that a call accesses. A field of an object reached through a
// pointer starts the path.
struct Place {
  const clang::VarDecl *var = nullptr;
  llvm::SmallVector<const clang::ValueDecl *, 4> path;
  clang::QualType type;

  // Whether it is in the state of a library, like errno or a stream, which
  // isn't a variable of the program.
  bool library_state = false;
};

// The expression that ref is translated to, like that of a structured
// binding, or null if it's translated to its variable.
const clang::Expr *GetAliasedExpr(clang::ASTContext &ctx,
                                  const clang::DeclRefExpr *ref) {
  if (auto *binding = clang::dyn_cast<clang::BindingDecl>(ref->getDecl())) {
    return binding->getBinding();
  }
  auto *var = clang::dyn_cast<clang::VarDecl>(ref->getDecl());
  return var && IsAliasOfInit(ctx, var) ? var->getInit() : nullptr;
}

Place GetPlace(clang::ASTContext &ctx, const clang::Expr *expr) {
  Place place{.type = expr->getType()};
  for (expr = IgnoreNoOpCasts(expr->IgnoreParens());;
       expr = IgnoreNoOpCasts(expr->IgnoreParens())) {
    // std::move and the like only compute a place.
    if (auto *arg = IgnoreTransparentStdCall(ctx, expr); arg != expr) {
      expr = arg;
      continue;
    }

    if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(expr)) {
      if (auto *aliased = GetAliasedExpr(ctx, ref)) {
        expr = aliased;
        continue;
      }
      auto *var = clang::dyn_cast<clang::VarDecl>(ref->getDecl());
      if (var && !var->getType()->isReferenceType()) {
        place.var = var;
      }
      break;
    }

    // References are accessed through pointers.
    auto *member = clang::dyn_cast<clang::MemberExpr>(expr);
    if (member && member->getMemberDecl()->getType()->isReferenceType()) {
      break;
    }

    auto *object = GetEnclosingObject(expr);
    if (!object) {
      if (member) {
        place.path.push_back(member->getMemberDecl());
      }
      break;
    }
    place.path.push_back(member ? member->getMemberDecl() : nullptr);
    expr = object;
  }
  std::ranges::reverse(place.path);
  return place;
}

// By the strict aliasing rule, a scalar is accessed only through its type, the
// signed or unsigned variant of it, or a character type.
bool TypesMayAlias(clang::ASTContext &ctx, clang::QualType a,
                   clang::QualType b) {
  if (a.isNull() || b.isNull()) {
    return true;
  }
  auto normalize = [&](clang::QualType type) {
    type = type.getCanonicalType().getUnqualifiedType();
    if (auto *enum_type = type->getAs<clang::EnumType>();
        enum_type && !enum_type->getDecl()->getIntegerType().isNull()) {
      type = enum_type->getDecl()->getIntegerType().getCanonicalType();
    }
    return type->isSignedIntegerType() ? ctx.getCorrespondingUnsignedType(type)
                                       : type;
  };

  a = normalize(a);
  b = normalize(b);
  return !a->isScalarType() || !b->isScalarType() || a->isCharType() ||
         b->isCharType() || (a->isPointerType() && b->isPointerType()) ||
         a == b;
}

bool PlacesMayAlias(
    clang::ASTContext &ctx, const Place &a, const Place &b,
    llvm::function_ref<bool(const clang::VarDecl *)> pointed_to) {
  if (a.var && b.var) {
    if (a.var != b.var) {
      return false;
    }
    for (auto [x, y] : llvm::zip(a.path, b.path)) {
      if (x && y && x != y) {
        return false;
      }
    }
    return true;
  }

  // An object reached through a pointer isn't a variable that no pointer is
  // made to, nor a scalar variable, if it's a field or in one. The state of a
  // library isn't a variable either.
  auto is_field = [](const Place &place) {
    return llvm::any_of(place.path, [](const clang::ValueDecl *decl) {
      return decl && clang::isa<clang::FieldDecl>(decl);
    });
  };
  auto scalar_var = [](const Place &place) {
    return place.var && place.path.empty() &&
           place.var->getType()->isScalarType();
  };
  if ((a.var && (!pointed_to(a.var) || b.library_state)) ||
      (b.var && (!pointed_to(b.var) || a.library_state)) ||
      (scalar_var(a) && is_field(b)) || (scalar_var(b) && is_field(a))) {
    return false;
  }
  return TypesMayAlias(ctx, a.type, b.type);
}

// Whether call only computes a place in its arguments, without accessing it,
// like std::string::operator[], which is translated to a Rust subscript.
bool ComputesPlace(clang::ASTContext &ctx, const clang::CallExpr *call) {
  if (IsTransparentStdCall(ctx, call)) {
    return true;
  }
  if (auto *rule = RuleRegistry::GetExprRule(ctx, call)) {
    return RuleRegistry::GetReferencedArg(ctx, call) &&
           rule->refExprEffect().empty();
  }
  auto *op = clang::dyn_cast<clang::CXXOperatorCallExpr>(call);
  auto *callee = call->getCalleeDecl();
  return op && callee && !IsUserDefinedDecl(callee) &&
         (op->getOperator() == clang::OO_Subscript ||
          op->getOperator() == clang::OO_Star ||
          op->getOperator() == clang::OO_Arrow);
}

bool CallMayHaveSideEffects(clang::ASTContext &ctx,
                            const clang::CallExpr *call) {
  auto *callee = call->getDirectCallee();
  if ((callee && (callee->hasAttr<clang::PureAttr>() ||
                  callee->hasAttr<clang::ConstAttr>())) ||
      ComputesPlace(ctx, call)) {
    return false;
  }

  // Library const methods don't modify objects.
  auto *method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(callee);
  return !method || !method->isConst() || !RuleRegistry::GetExprRule(ctx, call);
}

// Whether call may only write to the state of the library, but not to the
// program's objects. A library function can't name them, and so only reaches
// them through its arguments: not if they are numbers or point to constant
// numbers.
bool WritesOnlyLibraryState(const clang::CallExpr *call) {
  auto *callee = call->getDirectCallee();
  if (!callee || IsUserDefinedDecl(callee) || !callee->hasPrototype() ||
      callee->isVariadic() || clang::isa<clang::CXXMethodDecl>(callee)) {
    return false;
  }

  return llvm::all_of(
      callee->parameters(), [](const clang::ParmVarDecl *param) {
        auto type = param->getType();
        if (auto pointee = type->getPointeeType(); !pointee.isNull()) {
          if (!pointee.isConstQualified()) {
            return false;
          }
          type = pointee;
        }
        return type->isArithmeticType() || type->isEnumeralType() ||
               type->isVoidType();
      });
}

// Adds the objects that evaluating stmt reads, or writes, to places.
// Increments and compound assignments do both. Calls that don't just compute
// a place may read any object.
void AddAccesses(clang::ASTContext &ctx, const clang::Stmt *stmt, bool writes,
                 llvm::SmallVectorImpl<Place> &places) {
  if (!stmt || clang::isa<clang::UnaryExprOrTypeTraitExpr>(stmt)) {
    return;
  }

  auto *binary = clang::dyn_cast<clang::BinaryOperator>(stmt);
  auto *unary = clang::dyn_cast<clang::UnaryOperator>(stmt);
  auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(stmt);
  if (auto *call = clang::dyn_cast<clang::CallExpr>(stmt)) {
    if (writes ? CallMayHaveSideEffects(ctx, call)
               : !ComputesPlace(ctx, call)) {
      places.push_back(
          {.library_state = writes && WritesOnlyLibraryState(call)});
    }
  } else if (unary && unary->isIncrementDecrementOp()) {
    places.push_back(GetPlace(ctx, unary->getSubExpr()));
  } else if (binary && (writes ? binary->isAssignmentOp()
                               : binary->isCompoundAssignmentOp())) {
    places.push_back(GetPlace(ctx, binary->getLHS()));
  } else if (!writes) {
    auto *construct = clang::dyn_cast<clang::CXXConstructExpr>(stmt);
    if (cast && cast->getCastKind() == clang::CK_LValueToRValue) {
      places.push_back(GetPlace(ctx, cast->getSubExpr()));
    } else if (construct &&
               construct->getConstructor()->isCopyOrMoveConstructor()) {
      // A copy or move constructor reads the object it copies.
      places.push_back(GetPlace(ctx, construct->getArg(0)));
    }
  } else if (clang::isa<clang::CXXDeleteExpr, clang::CXXThrowExpr,
                        clang::StmtExpr>(stmt)) {
    places.emplace_back();
  } else if (auto *new_expr = clang::dyn_cast<clang::CXXNewExpr>(stmt);
             new_expr && new_expr->getOperatorNew() &&
             (IsPlacementNew(new_expr) ||
              IsUserDefinedDecl(new_expr->getOperatorNew()))) {
    // A user-defined operator new may access any object. A library one only
    // allocates the object, which its constructor, a child, initializes.
    places.emplace_back();
  } else if (auto *construct = clang::dyn_cast<clang::CXXConstructExpr>(stmt);
             construct && !construct->getConstructor()->isTrivial() &&
             IsUserDefinedDecl(construct->getConstructor())) {
    places.emplace_back();
  }

  if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(stmt)) {
    AddAccesses(ctx, GetAliasedExpr(ctx, ref), writes, places);
  }
  for (auto *child : stmt->children()) {
    AddAccesses(ctx, child, writes, places);
  }
}

bool AnyMayAlias(clang::ASTContext &ctx, llvm::ArrayRef<Place> a,
                 llvm::ArrayRef<Place> b,
                 llvm::function_ref<bool(const clang::VarDecl *)> pointed_to) {
  return llvm::any_of(a, [&](const Place &x) {
    return llvm::any_of(b, [&](const Place &y) {
      return PlacesMayAlias(ctx, x, y, pointed_to);
    });
  });
}
} // namespace

bool MayHaveSideEffects(clang::ASTContext &ctx, const clang::Expr *expr) {
  llvm::SmallVector<Place> writes;
  AddAccesses(ctx, expr, /*writes=*/true, writes);
  return !writes.empty();
}

bool WriteMayMovePlace(
    clang::ASTContext &ctx, const clang::Expr *lhs,
    llvm::function_ref<bool(const clang::VarDecl *)> pointed_to,
    llvm::function_ref<bool(const clang::VarDecl *)> read) {
  llvm::SmallVector<Place> reads;
  AddAccesses(ctx, lhs, /*writes=*/false, reads);

  if (read) {
    llvm::erase_if(reads, [&](const Place &place) {
      return !place.var || !read(place.var);
    });
  }

  return AnyMayAlias(ctx, GetPlace(ctx, lhs), reads, pointed_to);
}

bool MayWriteToPlace(
    clang::ASTContext &ctx, const clang::Expr *expr, const clang::Expr *lhs,
    llvm::function_ref<bool(const clang::VarDecl *)> pointed_to) {
  llvm::SmallVector<Place> accessed{GetPlace(ctx, lhs)};
  AddAccesses(ctx, lhs, /*writes=*/false, accessed);

  llvm::SmallVector<Place> writes;
  AddAccesses(ctx, expr, /*writes=*/true, writes);
  return AnyMayAlias(ctx, accessed, writes, pointed_to);
}

bool MayAccessSameValue(
    clang::ASTContext &ctx, const clang::Expr *expr, const clang::Expr *lhs,
    llvm::function_ref<bool(const clang::VarDecl *)> boxed) {
  auto place = GetPlace(ctx, lhs);
  if (place.var && !boxed(place.var)) {
    return false;
  }

  // An lvalue is read as a whole, like the right operand of a copy
  // assignment.
  llvm::SmallVector<Place> accesses;
  if (expr->isGLValue()) {
    accesses.push_back(GetPlace(ctx, expr));
  }
  AddAccesses(ctx, expr, /*writes=*/false, accesses);
  AddAccesses(ctx, expr, /*writes=*/true, accesses);

  // An object reached through a pointer, or accessed by a call, may be in
  // any Value.
  return llvm::any_of(accesses, [&](const Place &access) {
    return !access.var ||
           (boxed(access.var) && (!place.var || access.var == place.var));
  });
}
} // namespace cpp2rust

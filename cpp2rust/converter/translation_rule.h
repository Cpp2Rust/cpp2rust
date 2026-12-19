#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/Expr.h>
#include <clang/AST/ExprCXX.h>
#include <llvm/ADT/STLFunctionalExtras.h>
#include <llvm/Support/JSON.h>

#include <filesystem>
#include <optional>
#include <string>
#include <variant>
#include <vector>

#include "converter/factory.h"

namespace cpp2rust::TranslationRule {

static inline constexpr unsigned kMaxGenerics = 9;

struct TextFragment {
  std::string text;

  void dump() const;
};

enum class Access : int8_t { kBorrow, kBorrowMut, kMove, kTake };

struct PlaceholderFragment {
  unsigned n; // "a0", "a1", ...
  Access access;
  bool is_index_base = false;
  // Whether it is in a loop, a closure or a branch, which may evaluate it other
  // than once.
  bool conditional = false;

  void dump() const;
};

struct GenericFragment {
  unsigned n; // "T1", "T2", ...

  void dump() const;
};

struct VaArgsFragment {
  void dump() const;
};

struct InitFragment {
  bool conditional = false;

  void dump() const;
};

struct RetFragment {
  void dump() const;
};

struct MethodCallFragment; // forward declaration
struct RefExprFragment;
struct GenericCallFragment;

using BodyFragment = std::variant<
    TextFragment, PlaceholderFragment, GenericFragment, VaArgsFragment,
    InitFragment, RetFragment, std::unique_ptr<MethodCallFragment>,
    std::unique_ptr<RefExprFragment>, std::unique_ptr<GenericCallFragment>>;

struct MethodCallFragment {
  std::vector<BodyFragment> receiver;
  std::vector<BodyFragment> body;

  const PlaceholderFragment *getReceiverPlaceholder() const;
  void dump() const;
};

struct RefExprFragment {
  std::string prefix;
  // The statements that only compute the reference, e.g., its index.
  std::vector<BodyFragment> setup;
  std::vector<BodyFragment> inner;

  void dump() const;
};

struct GenericCallFragment {
  unsigned generic;
  std::string method;
  std::vector<std::vector<BodyFragment>> args;

  void dump() const;
};

struct BoundArg {
  enum class Kind { kGeneric, kTuple, kPath, kProjection, kAssoc, kOther };

  Kind kind;
  unsigned generic = 0;
  std::string name;
  std::string trait_name;
  std::vector<BoundArg> args;
};

struct Bound {
  std::string trait_name;
  std::vector<unsigned> args;
  std::vector<BoundArg> types;
};

// Whether pred holds for a fragment of body, or for one nested in them.
bool AnyFragment(llvm::ArrayRef<BodyFragment> body,
                 llvm::function_ref<bool(const BodyFragment &)> pred);

enum class ElemsKind { kVec, kArray };

enum class ReferenceMarker {
  kLvalue,
  kLvalueConst,
  kRvalue,
  kRvalueConst,
};

std::string_view GetBindMethod(ReferenceMarker marker);

struct Elems {
  ElemsKind kind;
  std::string type;
};

struct TypeInfo {
  std::vector<std::string> derives;
  std::string type;
  std::string cpp_type;
  bool is_refcount_pointer = false;
  bool is_unsafe_pointer = false;
  bool is_reference = false;
  std::optional<Elems> elems;
  unsigned generic = 0;
  std::optional<ReferenceMarker> reference_marker;
  bool is_parameter_object = false;

  bool is_pointer() const { return is_refcount_pointer || is_unsafe_pointer; }

  void dump() const;
};

struct ExprRule {
  std::vector<TypeInfo> params;
  TypeInfo init;
  TypeInfo ret;
  TypeInfo return_type;
  std::vector<std::vector<Bound>> generics; // "T1" -> [Ord, Clone]
  std::vector<BodyFragment> body;
  bool multi_statement = false;
  bool is_extern = false;
  bool returns_place = false;

  void dump() const;
  bool usesInit() const;
  // Whether the body constructs the result in the storage that ret points to.
  bool usesRet() const;
  // Whether the body constructs init whenever it is evaluated, as it uses init
  // unconditionally.
  bool alwaysConstructsInit() const;
  // The number of uses of init in the body.
  unsigned initCopies() const;
  // The operand of the reference that the body ends with, if it returns one.
  const std::vector<BodyFragment> *refExprOperand() const;
  // The statements of the body that compute the reference it returns.
  llvm::ArrayRef<BodyFragment> refExprEffect() const;
  // The statements, after the effect, that only compute the reference.
  llvm::ArrayRef<BodyFragment> refExprSetup() const;
  // Whether the reference may be dropped, leaving the statements before it:
  // it is to an argument, or to an element at an index of no argument.
  bool refExprDiscardable() const;
  // The placeholder of the argument that the reference is to, or to an element
  // of: a0 or a0[...].
  const PlaceholderFragment *refExprBase() const;

  // The arguments to bind to variables before the body, so that they are
  // evaluated once and in order: those with side effects that the body may
  // evaluate more than once, or after a later one, and those with side effects
  // evaluated before them. Values computed from others, which the body may
  // evaluate more than once, are bound too. Arguments a conditional init would
  // skip are bound without constructing init. args are those of expr.
  // With temporaries_in_place, the temporaries that the body takes the address
  // of are constructed where the body uses them, instead of being bound.
  std::vector<bool> argsToBind(clang::ASTContext &ctx, const clang::Expr *expr,
                               llvm::ArrayRef<clang::Expr *> args,
                               bool temporaries_in_place) const;

  // Whether the body is a single expression without blocks, so that only its
  // conditional placeholders are in a temporary scope of their own: those in
  // closures, branches and the right operands of && and ||.
  bool isFlatExpression() const;

  // Whether the body takes a pointer to arg, argument i of expr, rather than
  // its value.
  bool returnsMarker(const clang::Expr *call) const {
    return call->isGLValue() && !return_type.is_pointer() &&
           !return_type.is_reference && !returns_place &&
           !return_type.type.empty();
  }

  bool returnsPointer(const clang::Expr *call) const {
    return return_type.is_pointer() || returnsMarker(call);
  }

  bool takesAddress(clang::ASTContext &ctx, const clang::Expr *expr, unsigned i,
                    const clang::Expr *arg) const;

  // Whether the body takes a pointer to a temporary copy of arg, argument i
  // of expr, that a reference parameter is bound to.
  bool takesTemporaryAddress(clang::ASTContext &ctx, const clang::Expr *expr,
                             unsigned i, const clang::Expr *arg) const;
};

struct DefaultedType {
  std::vector<unsigned> generics;
  std::string type;
};

struct TypeRule {
  std::vector<BodyFragment> initializer; // Rust initializer expression
  unsigned generic = 0;
  std::vector<std::vector<Bound>> generics;
  TypeInfo type_info;
  std::vector<DefaultedType> defaulted;

  void dump() const;
};

ExprRule ParseExprRuleJSON(const llvm::json::Object &obj);

TypeRule ParseTypeRuleJSON(const llvm::json::Object &obj);
} // namespace cpp2rust::TranslationRule

#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/DeclCXX.h>
#include <clang/AST/Expr.h>
#include <clang/AST/Mangle.h>
#include <clang/AST/StmtCXX.h>
#include <clang/AST/Type.h>
#include <clang/Basic/TypeTraits.h>
#include <clang/Sema/Ownership.h>
#include <llvm/ADT/APSInt.h>
#include <llvm/ADT/STLFunctionalExtras.h>

#include <optional>
#include <span>
#include <string>
#include <string_view>
#include <tuple>
#include <unordered_map>
#include <unordered_set>
#include <vector>

#include "converter/translation_rule.h"
#include "logging.h"

namespace clang {
class Scope;
class Sema;
} // namespace clang

namespace cpp2rust {

class Converter;

bool IsBuiltinConstantP(const clang::Expr *expr);

bool IsGlobalVar(const clang::VarDecl *decl);

bool IsGlobalVar(const clang::Expr *expr);

bool IsRustConstEvaluableExpr(const clang::Expr *expr);

std::string GetEscapedCharLiteral(char character);

std::string GetAssertMessageAsString(const clang::Expr *expr,
                                     const clang::ASTContext &ctx);

bool IsComparisonWithNullOp(const clang::BinaryOperator *expr);

bool IsInMainFile(const clang::Decl *decl);

bool IsUnionArrayMember(const clang::Expr *base);

clang::Expr *SubscriptedArray(clang::Expr *base);

bool IsStringLiteralExpr(const clang::Expr *expr);

bool IsCodeUnitStringLiteral(const clang::StringLiteral *expr);

bool IsUserDefinedDecl(const clang::Decl *decl);

bool IsStructLiteral(const clang::Expr *expr);

bool IsAbstractUserClass(const clang::RecordDecl *decl);

bool IsLibraryOnlySpecialization(
    const clang::ClassTemplateSpecializationDecl *decl);

bool IsLibraryOnlySpecialization(const clang::FunctionDecl *decl);

bool ExprHasUserDefinedDecl(const clang::Expr *expr);

const clang::NamedDecl *GetFoundMemberDecl(const clang::MemberExpr *expr);

bool IsUnsignedArithOp(const clang::BinaryOperator *expr);

llvm::APSInt GetIntegerLiteralValue(const clang::ASTContext &ctx,
                                    const clang::IntegerLiteral *expr,
                                    const clang::QualType *type,
                                    bool char_is_signed);

bool IsMut(clang::QualType qual_type);

bool RustSizeDivergesFromC(clang::QualType qt);

std::vector<const clang::FieldDecl *>
GetFieldPath(const clang::ValueDecl *member);

bool IsMutatingCall(const clang::CallExpr *expr);

// The method of a prefix or postfix increment or decrement, or nullptr if
// opcode is neither.

// Calls fn on the methods of decl and on the instantiations of its method
// templates.
void ForEachMethod(const clang::CXXRecordDecl *decl,
                   llvm::function_ref<void(clang::CXXMethodDecl *)> fn);

void ForEachTemplateInstantiatedMethod(
    const clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXMethodDecl *)> fn);

const char *GetIncDecMethod(clang::UnaryOperatorKind opcode);

bool IsOverloadedMethod(const clang::CXXMethodDecl *decl);

unsigned GetMethodIndex(const clang::CXXMethodDecl *decl);

const char *GetCopyOrMoveName(const clang::CXXMethodDecl *method);

bool CanUseCopyOrMoveName(const clang::CXXMethodDecl *decl,
                          const std::string &name);

struct RecordTraitSpelling {
  const char *signature = nullptr;
  const char *receiver = nullptr;
  const char *constructor = nullptr;
};

// A trait of libcc2rs that C++ classes implement, which has the same name in
// both models.
struct RecordTrait {
  const char *method;
  const char *name;
  RecordTraitSpelling refcount;
  RecordTraitSpelling unsafe;
};

inline constexpr RecordTrait kDefaultConstructible{
    "default_constructor",
    "DefaultConstructible",
    {"fn constructor(this: Ptr<Self>, _: ())", "this.clone()",
     "Constructor<()>"},
    {"unsafe fn constructor(this: *mut Self, _: ())", "this",
     "Constructor<()>"}};
inline constexpr RecordTrait kCopyConstructible{
    "copy_constructor",
    "CopyConstructible",
    {"fn constructor(this: Ptr<Self>, _: (LvalueRef<Const<Self>>,))",
     "this.clone()", "Constructor<(LvalueRef<Const<Self>>,)>"},
    {"unsafe fn constructor(this: *mut Self, _: (LvalueRef<Const<Self>>,))",
     "this", "Constructor<(LvalueRef<Const<Self>>,)>"}};
inline constexpr RecordTrait kMoveConstructible{
    "move_constructor",
    "MoveConstructible",
    {"fn constructor(this: Ptr<Self>, _: (RvalueRef<Self>,))", "this.clone()",
     "Constructor<(RvalueRef<Self>,)>"},
    {"unsafe fn constructor(this: *mut Self, _: (RvalueRef<Self>,))", "this",
     "Constructor<(RvalueRef<Self>,)>"}};
inline constexpr RecordTrait kCopyAssignable{
    "copy_assign",
    "CopyAssignable",
    {"fn copy_assign(this: Ptr<Self>, _: LvalueRef<Const<Self>>) -> Ptr<Self>",
     "this.clone()"},
    {"unsafe fn copy_assign(this: *mut Self, _: LvalueRef<Const<Self>>) -> "
     "*mut Self",
     "this"}};
inline constexpr RecordTrait kMoveAssignable{
    "move_assign",
    "MoveAssignable",
    {"fn move_assign(this: Ptr<Self>, _: RvalueRef<Self>) -> Ptr<Self>",
     "this.clone()"},
    {"unsafe fn move_assign(this: *mut Self, _: RvalueRef<Self>) -> *mut Self",
     "this"}};
inline constexpr RecordTrait kSwappable{
    "swap",
    "Swappable",
    {"fn swap(this: Ptr<Self>, _: Ptr<Self>)", "this.clone()"},
    {"unsafe fn swap(this: *mut Self, _: *mut Self)", "this"}};
inline constexpr RecordTrait kDestructible{
    "destroy",
    "Destructible",
    {"fn destroy(this: Ptr<Self>)", "this.clone()"},
    {"unsafe fn destroy(this: *mut Self)", "this"}};
inline constexpr RecordTrait kTriviallyDefaultConstructible{
    nullptr, "TriviallyDefaultConstructible"};
inline constexpr RecordTrait kTriviallyDestructible{nullptr,
                                                    "TriviallyDestructible"};
inline constexpr RecordTrait kDefaultInitializable{nullptr,
                                                   "DefaultInitializable"};
inline constexpr RecordTrait kMovable{nullptr, "Movable"};
inline constexpr RecordTrait kCopyable{nullptr, "Copyable"};
inline constexpr RecordTrait kTriviallyCopyable{nullptr, "TriviallyCopyable"};
inline constexpr RecordTrait kTrivial{nullptr, "Trivial"};
inline constexpr RecordTrait kMemberwise{nullptr, "Memberwise"};

const RecordTrait *GetRecordTrait(const clang::CXXMethodDecl *method);

const RecordTrait *GetMethodTrait(const clang::FunctionDecl *decl);

bool IsConstructibleFromConstructor(const clang::FunctionDecl *decl);

const clang::ParmVarDecl *GetCopyOrMoveSource(const clang::FunctionDecl *decl);

enum class OperatorForm { kBinary, kUnary, kArrow, kSubscript };

struct OperatorTrait {
  OperatorForm form;
  int opcode;
  const char *name;
  bool is_comparison = false;
  bool has_test = false;
  bool is_mutable = false;
  bool is_slot = false;
};

inline constexpr OperatorTrait kCpp17EqualityComparable{
    OperatorForm::kBinary, clang::BO_EQ, "equal", true, true};
inline constexpr OperatorTrait kNotEqualComparable{
    OperatorForm::kBinary, clang::BO_NE, "not_equal", true, true};
inline constexpr OperatorTrait kLessThanComparable{
    OperatorForm::kBinary, clang::BO_LT, "less", true, true};
inline constexpr OperatorTrait kGreaterThanComparable{
    OperatorForm::kBinary, clang::BO_GT, "greater", true, true};
inline constexpr OperatorTrait kLessEqualComparable{
    OperatorForm::kBinary, clang::BO_LE, "less_equal", true, true};
inline constexpr OperatorTrait kGreaterEqualComparable{
    OperatorForm::kBinary, clang::BO_GE, "greater_equal", true, true};
inline constexpr OperatorTrait kThreeWayComparable{
    OperatorForm::kBinary, clang::BO_Cmp, "three_way", true};

inline constexpr const OperatorTrait *kRelationalComparisonTraits[] = {
    &kCpp17EqualityComparable, &kNotEqualComparable,  &kLessThanComparable,
    &kGreaterThanComparable,   &kLessEqualComparable, &kGreaterEqualComparable};

inline constexpr OperatorTrait kUnaryOperatorTraits[] = {
    {OperatorForm::kUnary, clang::UO_Deref, "indirection"},
    {OperatorForm::kArrow, 0, "class_member_access"},
    {OperatorForm::kUnary, clang::UO_AddrOf, "address_of"},
    {OperatorForm::kUnary, clang::UO_Plus, "unary_plus", false, false, false,
     true},
    {OperatorForm::kUnary, clang::UO_Minus, "unary_minus", false, false, false,
     true},
    {OperatorForm::kUnary, clang::UO_Not, "bitwise_not", false, false, false,
     true},
    {OperatorForm::kUnary, clang::UO_LNot, "logical_not"},
    {OperatorForm::kUnary, clang::UO_PreInc, "prefix_increment", false, false,
     true},
    {OperatorForm::kUnary, clang::UO_PostInc, "postfix_increment", false, false,
     true, true},
    {OperatorForm::kUnary, clang::UO_PreDec, "prefix_decrement", false, false,
     true},
    {OperatorForm::kUnary, clang::UO_PostDec, "postfix_decrement", false, false,
     true, true},
};

inline constexpr OperatorTrait kBinaryOperatorTraits[] = {
    {OperatorForm::kBinary, clang::BO_Mul, "multiplication", false, false,
     false, true},
    {OperatorForm::kBinary, clang::BO_Div, "division", false, false, false,
     true},
    {OperatorForm::kBinary, clang::BO_Rem, "remainder", false, false, false,
     true},
    {OperatorForm::kBinary, clang::BO_Add, "addition", false, false, false,
     true},
    {OperatorForm::kBinary, clang::BO_Sub, "subtraction", false, false, false,
     true},
    {OperatorForm::kBinary, clang::BO_Shl, "left_shift", false, false, false,
     true},
    {OperatorForm::kBinary, clang::BO_Shr, "right_shift", false, false, false,
     true},
    {OperatorForm::kBinary, clang::BO_And, "bitwise_and", false, false, false,
     true},
    {OperatorForm::kBinary, clang::BO_Xor, "bitwise_xor", false, false, false,
     true},
    {OperatorForm::kBinary, clang::BO_Or, "bitwise_or", false, false, false,
     true},
    {OperatorForm::kBinary, clang::BO_LAnd, "logical_and"},
    {OperatorForm::kBinary, clang::BO_LOr, "logical_or"},
    {OperatorForm::kBinary, clang::BO_Comma, "comma"},
    {OperatorForm::kBinary, clang::BO_PtrMemI, "pointer_to_member"},
    {OperatorForm::kSubscript, 0, "subscripting"},
    {OperatorForm::kBinary, clang::BO_MulAssign, "multiplication_assignment",
     false, false, true},
    {OperatorForm::kBinary, clang::BO_DivAssign, "division_assignment", false,
     false, true},
    {OperatorForm::kBinary, clang::BO_RemAssign, "remainder_assignment", false,
     false, true},
    {OperatorForm::kBinary, clang::BO_AddAssign, "addition_assignment", false,
     false, true},
    {OperatorForm::kBinary, clang::BO_SubAssign, "subtraction_assignment",
     false, false, true},
    {OperatorForm::kBinary, clang::BO_ShlAssign, "left_shift_assignment", false,
     false, true},
    {OperatorForm::kBinary, clang::BO_ShrAssign, "right_shift_assignment",
     false, false, true},
    {OperatorForm::kBinary, clang::BO_AndAssign, "bitwise_and_assignment",
     false, false, true},
    {OperatorForm::kBinary, clang::BO_XorAssign, "bitwise_xor_assignment",
     false, false, true},
    {OperatorForm::kBinary, clang::BO_OrAssign, "bitwise_or_assignment", false,
     false, true},
};

clang::QualType GetOperatorRhsType(const clang::FunctionDecl *fn);

const clang::CXXRecordDecl *GetOperatorRecord(const clang::FunctionDecl *fn);

std::vector<clang::QualType>
GetOperatorOperandTypes(const clang::CXXRecordDecl *decl);

struct DeclaredOperator {
  const OperatorTrait *trait;
  clang::VarDecl *lhs;
  clang::VarDecl *rhs;
  clang::Expr *expr;
  clang::Expr *test;
  bool lhs_parameter_object = false;
  bool rhs_parameter_object = false;
};

struct Operators {
  clang::QualType lhs_type;
  clang::QualType rhs_type;
  clang::VarDecl *lhs;
  clang::VarDecl *mutable_lhs;
  clang::VarDecl *rhs;
  std::unordered_map<const OperatorTrait *, clang::Expr *> exprs;
  std::unordered_map<const OperatorTrait *, clang::Expr *> tests;
  std::vector<DeclaredOperator> declared;

  bool Has(const OperatorTrait &trait) const;
};

struct HeterogeneousOperators {
  clang::QualType other;
  Operators forward;
  Operators reverse;
};

struct RecordOperators {
  Operators self;
  std::vector<HeterogeneousOperators> others;
};

const RecordOperators &GetRecordOperators(clang::Sema &sema,
                                          const clang::CXXRecordDecl *decl);

// [cmp.concept]: whether operators model three_way_comparable, that is, all
// relational comparisons exist and <=> yields a comparison category.
bool ModelsThreeWayComparable(clang::ASTContext &ctx,
                              const Operators &operators);

// The expression that build builds, as at the end of the translation unit,
// with the templates that it uses instantiated; null if it is ill-formed.
clang::Expr *BuildInTranslationUnit(
    clang::Sema &sema,
    llvm::function_ref<clang::ExprResult(clang::Scope *)> build);

// Whether method is a C++ defaulted copy or move member that is translated as
// a memberwise derive of its trait, rather than from its body.
bool IsDerivedCopyOrMove(const clang::CXXMethodDecl *method);

// The trait methods of the members of decl that IsDerivedCopyOrMove.
std::vector<const char *> GetDerivedCopyOrMoves(const clang::RecordDecl *decl);

bool IsUserDefinedCopyConstructor(const clang::CXXConstructorDecl *ctor);

bool IsConvertibleCopyOrMoveConstructor(const clang::CXXConstructorDecl *ctor);

// Whether ctor, a copy constructor, is translated: it is user-written, or it is
// defaulted and copies a field with a translated copy constructor.
bool IsConvertibleCopyConstructor(const clang::CXXConstructorDecl *ctor);

// Whether ctor is a defaulted default constructor that is translated, as it
// is not trivial.
bool IsConvertibleDefaultConstructor(const clang::CXXConstructorDecl *ctor);

bool IsDefaultedMoveConstructor(const clang::CXXConstructorDecl *ctor);

bool IsConvertibleMoveConstructor(const clang::CXXConstructorDecl *ctor);

bool MovesRuleArg(clang::Expr *expr, unsigned arg_idx, clang::Expr *arg,
                  TranslationRule::Access access);

// Whether decl has a move constructor converted to a move_from method.
bool HasMoveFromConstructor(const clang::RecordDecl *decl);

bool MovesFromArg(clang::Expr *expr, unsigned arg_idx, clang::Expr *arg);

void ForEachConvertingConstructor(
    clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXConstructorDecl *)> fn);

bool IsImplicitConversionOperator(const clang::CXXMethodDecl *method);

bool HasImplicitConversions(const clang::RecordDecl *decl);

bool IsConvertibleMoveAssignment(const clang::CXXMethodDecl *method);

bool IsConvertibleCopyAssignment(const clang::CXXMethodDecl *method);

// Whether decl has a copy assignment operator converted to a copy_assign
// method.
bool HasCopyAssignOperator(const clang::RecordDecl *decl);

// Whether decl has a move assignment operator converted to a move_assign
// method.
bool HasMoveAssignOperator(const clang::RecordDecl *decl);

bool IsConvertibleImplicitMember(const clang::CXXMethodDecl *method);

bool IsConvertedConstructor(const clang::CXXConstructorDecl *decl);

clang::CXXConstructorDecl *
GetUserDefinedCopyConstructor(const clang::RecordDecl *decl);

bool HasCallableCopyConstructor(const clang::RecordDecl *decl);

bool HasDefaultedCopyConstructor(const clang::RecordDecl *decl);

// Whether copying an object of decl runs a copy constructor that the user
// wrote, of decl or of an object in it. Such a type has no Clone: it is copied
// by its copy constructor, through CopyConstructible.
bool HasUserCopyConstructor(const clang::RecordDecl *decl);

bool IsTriviallyCopyable(const clang::RecordDecl *decl);

bool RecordHasOnlyReferenceFields(const clang::RecordDecl *decl);

bool HasDefaultedCopyAssignment(const clang::RecordDecl *decl);

bool IsRValueConvertingConstructor(const clang::CXXConstructorDecl *ctor);

bool UsesReturnSlot(clang::QualType type);

bool IsReturnSlotCall(const clang::Expr *expr);

// Whether expr is a call to a library function whose rule constructs the
// result in storage.
bool IsSlotRuleCall(const clang::Expr *expr);

const clang::InitListExpr *GetSemanticForm(const clang::InitListExpr *list);

bool IsStorageInitList(const clang::InitListExpr *list);

bool BuildsInStorage(const clang::Expr *expr);

const clang::Expr *
GetTemporaryPlacementInitializer(const clang::ASTContext &ctx,
                                 const clang::Expr *temporary,
                                 clang::QualType type);

bool IsPassThroughConstructor(const clang::CXXConstructorDecl *ctor);

bool MethodNeedsMutableReceiver(const clang::CXXMethodDecl *method);

bool IsConvertibleCXXRecordDecl(const clang::CXXRecordDecl *decl);

bool IsConvertibleCXXMethodDecl(const clang::CXXMethodDecl *decl);

bool IsComparisonOperator(const clang::FunctionDecl *fn);

bool IsBinaryTraitOperator(const clang::FunctionDecl *fn);

void DefineImplicitMembers(clang::Sema &sema, clang::CXXRecordDecl *decl);

bool IsEmittableMethod(clang::CXXMethodDecl *method);

bool IsMethodOnPtr(const clang::CXXMethodDecl *method);

bool IsConvertibleFunctionDecl(const clang::FunctionDecl *decl);

bool IsStdDecl(const clang::NamedDecl *decl, llvm::StringRef name);

bool IsUniquePtr(clang::QualType type);

bool IsCallToOstream(clang::CallExpr *expr);

bool IsCDecl(const clang::NamedDecl *decl, llvm::StringRef name);

bool IsStdFunction(const clang::Expr *expr, llvm::StringRef name);

bool IsAsciiStringLiteral(const clang::StringLiteral *str);

bool IsInitExprOfStringLiteral(const clang::InitListExpr *expr);

bool IsLiteral(const clang::Expr *expr);

std::vector<clang::CXXConstructorDecl *>
GetTemplateInstantiatedCtors(clang::CXXRecordDecl *decl);

unsigned GetNumberOfConvertingCtors(clang::CXXRecordDecl *decl);

unsigned GetCtorIndex(clang::CXXConstructorDecl *ctor);

unsigned GetDeclaredCtorIndex(const clang::CXXConstructorDecl *ctor);

bool IsReferenceToObject(clang::QualType type);

// Whether the constructors of type implement Constructor, as do those with
// parameters of type, or of references or pointers to it.
bool ImplementsConstructor(clang::QualType type);

bool UsesPointerMarker(clang::QualType type);

std::optional<std::string> GetInitMethod(const clang::FunctionDecl *decl);

bool IsEmittedConstructor(clang::CXXConstructorDecl *ctor);

clang::CXXConstructorDecl *
GetUserDefinedDefaultConstructor(const clang::CXXRecordDecl *decl);

clang::CXXConstructorDecl *
GetConvertedDefaultConstructor(const clang::RecordDecl *decl);

bool HasUsableDefaultArg(const clang::ParmVarDecl *param);

std::string GetFileName(const clang::Decl *decl);

unsigned GetLineNumber(const clang::Decl *decl);

unsigned GetColumnNumber(const clang::Decl *decl);

unsigned GetArraySize(clang::QualType array_type);

void SetMangleContext(clang::MangleContext *context);

clang::MangleContext *GetMangleContext();

std::string GetID(const clang::Decl *decl);
std::string GetMethodID(const clang::CXXMethodDecl *decl);

void EscapeRustKeyword(std::string &name);

std::string GetNamedDeclAsString(const clang::NamedDecl *decl);

std::string DisambiguateAnonymousTag(const clang::TagDecl *tag);

clang::QualType GetTypeForDecl(clang::ASTContext &ctx,
                               const clang::NamedDecl *decl);

bool HasFunctionParameterPack(const clang::FunctionDecl *decl);

const char *AccessSpecifierAsString(clang::AccessSpecifier spec);

template <class T> llvm::SmallString<16> GetNumAsString(const T &num) {
  llvm::SmallString<16> small_string;
  num.toString(small_string, 10, false);
  return small_string;
}

std::string GetNumAsString(llvm::APFloat value);

clang::QualType GetReturnTypeOfFunction(const clang::CallExpr *expr);

const char *GetOverloadedOperator(const clang::FunctionDecl *decl);

std::string GetFunctionBaseName(const clang::FunctionDecl *decl);

void ToIdentifier(std::string &name);

// Whether record has a method with the given identifier.
bool HasMethodNamed(const clang::CXXRecordDecl *record, llvm::StringRef name);

bool IsImplicitAssignmentCall(const clang::CallExpr *expr);
bool IsUserOperatorCall(const clang::CXXOperatorCallExpr *expr);

const clang::CXXRecordDecl *AsLambdaClass(clang::QualType type);

const clang::CXXMethodDecl *AsLambdaOperatorCall(const clang::FunctionDecl *fn);

void ForEachLambdaCallOperator(
    const clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXMethodDecl *)> fn);

clang::CXXMethodDecl *
AsLambdaCallOperator(const clang::CXXConversionDecl *conversion);

unsigned GetLambdaSpecializationIndex(const clang::FunctionDecl *call_operator);

const clang::LambdaCapture *AsLambdaCapture(const clang::FieldDecl *field);

bool IsLambdaCopyOrMoveConstructor(const clang::CXXConstructorDecl *ctor);

bool LambdaNeedsDestruction(const clang::CXXRecordDecl *decl);

clang::Expr *AsLambdaUncapturedConstant(const clang::FunctionDecl *fn,
                                        clang::DeclRefExpr *expr);

const clang::FieldDecl *AsLambdaCaptureThis(const clang::FunctionDecl *fn);

clang::QualType GetPassedParamType(const clang::ASTContext &ctx,
                                   clang::QualType type);

clang::QualType GetConvertedVarType(const clang::ValueDecl *decl);

clang::QualType GetDeclRefType(const clang::FunctionDecl *fn,
                               const clang::Expr *expr,
                               const clang::ValueDecl *decl);

clang::CXXDestructorDecl *
GetUserDefinedDestructor(const clang::CXXRecordDecl *decl);

bool IsConvertedDestructor(const clang::CXXDestructorDecl *dtor);

// A copy assignment operator that the user wrote but that isn't a
// CopyAssignable method, as it takes its argument by value or doesn't return a
// reference. CopyAssignable, and MoveAssignable if WrapsMoveAssignment, call
// it.
const clang::CXXMethodDecl *
GetWrappedCopyAssignment(const clang::CXXRecordDecl *decl);

bool WrapsMoveAssignment(const clang::CXXRecordDecl *decl);

bool ImplementsRecordTrait(const clang::RecordDecl *decl,
                           const RecordTrait &trait);

bool TypeNeedsDestruction(clang::QualType type);

bool HasFieldsNeedingDestruction(const clang::CXXRecordDecl *decl);

// Whether an object of decl has a destructor to run. Such a type has no
// Default: it is constructed by its default constructor, through
// DefaultConstructible.
bool RecordNeedsDestruction(const clang::RecordDecl *decl);

// The fields of decl that need destruction, in the order they are destroyed.
std::vector<const clang::FieldDecl *>
FieldsToDestroy(const clang::CXXRecordDecl *decl);

// The parameters of the definition of decl if there is one, as their names
// may differ from those of the declaration.
llvm::ArrayRef<clang::ParmVarDecl *>
DefinitionParameters(const clang::FunctionDecl *decl);

clang::Expr *ToAddrOf(clang::ASTContext &ctx, clang::Expr *expr);

clang::ConditionalOperator *
MakeConditionalAddrOf(clang::ASTContext &ctx, clang::ConditionalOperator *expr);

clang::CXXConstructExpr *MakeConstructExpr(clang::ASTContext &ctx,
                                           clang::QualType type,
                                           clang::CXXConstructorDecl *ctor,
                                           llvm::ArrayRef<clang::Expr *> args);

clang::CXXConstructExpr *
MakeDefaultConstructExpr(clang::ASTContext &ctx,
                         const clang::CXXRecordDecl *decl,
                         clang::CXXConstructorDecl *ctor);

clang::CXXConstructExpr *GetArrayNewElementConstruct(clang::ASTContext &ctx,
                                                     clang::CXXNewExpr *expr);

std::optional<clang::ArrayRef<clang::TemplateArgument>>
GetTemplateArgs(clang::QualType qual_type, clang::Expr *expr = nullptr);

clang::Expr *GetCallObject(clang::CallExpr *expr);

clang::Expr *GetCallee(clang::CallExpr *expr);

std::unordered_set<const clang::ValueDecl *>
GetAllVars(const clang::Stmt *stmt);

bool ReferencesVar(const clang::Stmt *stmt, const clang::VarDecl *var);

// Whether a and b refer to a common variable or field.
bool ReferToCommonVar(const clang::Stmt *a, const clang::Stmt *b);

// Whether stmt refers to a pointer or reference variable or field, through
// which it may access any object.
bool RefersToPointer(const clang::Stmt *stmt);

bool DefaultInitHasSideEffects(const clang::ASTContext &ctx,
                               clang::QualType type);

bool IsTriviallyDefaultConstructible(const clang::RecordDecl *decl);

clang::Expr *GetFieldInitializer(const clang::CXXConstructorDecl *ctor,
                                 const clang::FieldDecl *field);

bool HasValueDefaultConstructor(const clang::RecordDecl *decl);

bool ConstructsDefaultValue(const clang::CXXConstructorDecl *ctor);

bool ReferencesThis(const clang::Stmt *stmt);

// Whether evaluating `stmt` reads a value from memory, e.g., a pointer.
bool ReadsMemory(const clang::Stmt *stmt);

// Whether stmt materializes a temporary, which a value may point to.
bool CreatesTemporary(const clang::Stmt *stmt);

bool HasReceiver(clang::Expr *expr);

std::optional<clang::QualType> GetParamType(clang::Expr *expr,
                                            unsigned arg_idx);

bool IsUserCall(clang::ASTContext &ctx, const clang::Expr *expr);

bool CallCanReturnArg(clang::ASTContext &ctx, clang::Expr *expr,
                      unsigned arg_idx);

std::optional<clang::QualType> GetParamImplicitConvertTarget(clang::Expr *expr,
                                                             unsigned arg_idx);

// Build unified args for a call expression: for member calls, the receiver
// becomes a0 and call args shift to a1, a2, etc. For operator/free calls,
// args are used as-is.
std::vector<clang::Expr *>
BuildUnifiedArgs(clang::Expr *expr, clang::Expr **args, unsigned num_args);

clang::Expr *BuildInitExpr(clang::Sema &sema, clang::QualType type,
                           llvm::ArrayRef<clang::Expr *> args,
                           clang::SourceLocation loc);

bool EvaluateTypeTrait(clang::Sema &sema, clang::TypeTrait kind,
                       llvm::ArrayRef<clang::QualType> types);

bool IsCpp17Allocator(const clang::CXXRecordDecl *decl);

void InstantiateAllocatorMembers(clang::Sema &sema, clang::CXXRecordDecl *decl);

clang::QualType GetAllocatorMemberType(const clang::CXXRecordDecl *decl,
                                       llvm::StringRef name);

std::vector<const char *>
GetTrueAllocatorFacts(clang::Sema &sema, const clang::CXXRecordDecl *decl);

bool IsVaListType(clang::QualType type);

bool IsAliasOfInit(clang::ASTContext &ctx, const clang::VarDecl *var);

bool NeedsImplicitScalarCast(clang::ASTContext &ctx, clang::QualType from,
                             clang::QualType to);

clang::QualType GetExprPointee(clang::ASTContext &ctx, const clang::Expr *from,
                               clang::QualType to);

bool NeedsImplicitPointeeCast(Converter &converter, const clang::Expr *from,
                              clang::QualType to);

bool NeedsRefBindingTemp(clang::ASTContext &ctx, const clang::Expr *arg,
                         clang::QualType param_type);

// The type of parameter i of the callee of call, a reference, if its argument
// is bound to it through a temporary.
std::optional<clang::QualType>
GetRefBindingTempType(clang::ASTContext &ctx, const clang::CallExpr *call,
                      unsigned i);

// The value that a transparent union argument is initialized with, or expr.
clang::Expr *IgnoreTransparentUnion(clang::Expr *expr);

bool IsTypedefMappedType(clang::ASTContext &ctx, clang::QualType type);

std::optional<clang::QualType> GetOperandImplicitConversionTarget(
    clang::ASTContext &ctx, const clang::BinaryOperator *op,
    const clang::Expr *operand, const clang::Expr *sibling);

bool IsBuiltinVaStart(const clang::CallExpr *expr);

bool IsBuiltinVaEnd(const clang::CallExpr *expr);

bool IsBuiltinVaCopy(const clang::CallExpr *expr);

bool IsConstantEvaluatedQuery(const clang::CallExpr *expr);

bool HasConstantEvaluatedInit(const clang::ASTContext &ctx,
                              const clang::VarDecl *decl);

bool IsTransparentStdCall(clang::ASTContext &ctx, const clang::CallExpr *expr);

const clang::Expr *IgnoreTransparentStdCall(clang::ASTContext &ctx,
                                            const clang::Expr *expr);

bool IsTemporaryObject(clang::ASTContext &ctx, const clang::Expr *expr);

bool ContainsVAArgExpr(const clang::Stmt *stmt);

clang::Expr *NormalizeToBool(clang::Expr *expr, clang::ASTContext &ctx);

struct SwitchArm {
  std::vector<clang::Stmt *> body;
  llvm::StringRef label;
  clang::SwitchCase *head;
  bool is_default_case;
  bool has_fallthrough;
  // Whether the case is [[unlikely]].
  bool cold = false;
};

std::vector<SwitchArm> AnalyzeSwitchArms(clang::CompoundStmt *body);

bool CompoundHasTopLevelLabel(const clang::CompoundStmt *compound);

std::string_view Trim(std::string_view s);

void Unwrap(std::string &s, std::string_view prefix, std::string_view suffix);

void ReplaceAll(std::string &str, std::string_view from, std::string_view to);

// The method that casts a pointer to from into a pointer to to when only
// their constness differs, or nullptr if it doesn't.
const char *GetConstCastSuffix(clang::QualType to, clang::QualType from);

} // namespace cpp2rust

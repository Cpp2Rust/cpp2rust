// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <type_traits>

namespace cpp2rust_requirements {

// [meta.rel]/5: To test() { return declval<From>(); }
namespace ConvertibleTo {
template <class Self, class To> To convert(Self &&from) {
  return static_cast<Self &&>(from);
}
} // namespace ConvertibleTo

// [class.conv.fct], [dcl.init.general]/16.6.3
namespace ConversionFunction {
template <class Self, class To>
auto convert(Self &&from)
    -> decltype(static_cast<To>(static_cast<Self &&>(from))) {
  return static_cast<To>(static_cast<Self &&>(from));
}
} // namespace ConversionFunction

// [utility.arg.requirements] Table 28
namespace Cpp17EqualityComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using EqualResult = decltype(static_cast<L (*)()>(nullptr)() ==
                             static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto equal(L a, R b) -> EqualResult<Self, U, L, R> {
  return a == b;
}

namespace optional_clauses {
// type EqualResult: BooleanTestable
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void boolean_testable(L a, R b) {
  ConvertibleTo::convert<EqualResult<Self, U, L, R>, bool>(a == b);
}
} // namespace optional_clauses
} // namespace Cpp17EqualityComparable

// [cmp.concept]
namespace NotEqualComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using NotEqualResult = decltype(static_cast<L (*)()>(nullptr)() !=
                                static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto not_equal(L a, R b) -> NotEqualResult<Self, U, L, R> {
  return a != b;
}

namespace optional_clauses {
// type NotEqualResult: BooleanTestable
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void boolean_testable(L a, R b) {
  ConvertibleTo::convert<NotEqualResult<Self, U, L, R>, bool>(a != b);
}
} // namespace optional_clauses
} // namespace NotEqualComparable

// [utility.arg.requirements] Table 29
namespace LessThanComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using Result =
    decltype(static_cast<L (*)()>(nullptr)() < static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto less(L a, R b) -> Result<Self, U, L, R> {
  return a < b;
}

namespace optional_clauses {
// type Result: BooleanTestable
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void boolean_testable(L a, R b) {
  ConvertibleTo::convert<Result<Self, U, L, R>, bool>(a < b);
}
} // namespace optional_clauses
} // namespace LessThanComparable

// [cmp.concept]
namespace GreaterThanComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using GreaterResult =
    decltype(static_cast<L (*)()>(nullptr)() > static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto greater(L a, R b) -> GreaterResult<Self, U, L, R> {
  return a > b;
}

namespace optional_clauses {
// type GreaterResult: BooleanTestable
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void boolean_testable(L a, R b) {
  ConvertibleTo::convert<GreaterResult<Self, U, L, R>, bool>(a > b);
}
} // namespace optional_clauses
} // namespace GreaterThanComparable

// [cmp.concept]
namespace LessEqualComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using LessEqualResult = decltype(static_cast<L (*)()>(nullptr)() <=
                                 static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto less_equal(L a, R b) -> LessEqualResult<Self, U, L, R> {
  return a <= b;
}

namespace optional_clauses {
// type LessEqualResult: BooleanTestable
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void boolean_testable(L a, R b) {
  ConvertibleTo::convert<LessEqualResult<Self, U, L, R>, bool>(a <= b);
}
} // namespace optional_clauses
} // namespace LessEqualComparable

// [cmp.concept]
namespace GreaterEqualComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using GreaterEqualResult = decltype(static_cast<L (*)()>(nullptr)() >=
                                    static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto greater_equal(L a, R b) -> GreaterEqualResult<Self, U, L, R> {
  return a >= b;
}

namespace optional_clauses {
// type GreaterEqualResult: BooleanTestable
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void boolean_testable(L a, R b) {
  ConvertibleTo::convert<GreaterEqualResult<Self, U, L, R>, bool>(a >= b);
}
} // namespace optional_clauses
} // namespace GreaterEqualComparable

// [expr.unary.op]/1
namespace Indirection {
template <class Self, class L = const Self &>
using IndirectionResult = decltype(*static_cast<L (*)()>(nullptr)());

template <class Self, class L = const Self &>
auto indirection(L a) -> IndirectionResult<Self, L> {
  return *a;
}
} // namespace Indirection

// [over.ref]
namespace ClassMemberAccess {
template <class Self, class L = const Self &>
using ClassMemberAccessResult =
    decltype(static_cast<L (*)()>(nullptr)().operator->());

template <class Self, class L = const Self &>
auto class_member_access(L a) -> ClassMemberAccessResult<Self, L> {
  return a.operator->();
}
} // namespace ClassMemberAccess

// [expr.unary.op]/3
namespace AddressOf {
template <class Self, class L = const Self &>
using AddressOfResult = decltype(&static_cast<L (*)()>(nullptr)());

template <class Self, class L = const Self &>
auto address_of(L a) -> AddressOfResult<Self, L> {
  return &a;
}
} // namespace AddressOf

// [expr.unary.op]/7
namespace UnaryPlus {
template <class Self, class L = const Self &>
using UnaryPlusResult = decltype(+static_cast<L (*)()>(nullptr)());

template <class Self, class L = const Self &>
auto unary_plus(L a) -> UnaryPlusResult<Self, L> {
  return +a;
}
} // namespace UnaryPlus

// [expr.unary.op]/8
namespace UnaryMinus {
template <class Self, class L = const Self &>
using UnaryMinusResult = decltype(-static_cast<L (*)()>(nullptr)());

template <class Self, class L = const Self &>
auto unary_minus(L a) -> UnaryMinusResult<Self, L> {
  return -a;
}
} // namespace UnaryMinus

// [expr.unary.op]/10
namespace BitwiseNot {
template <class Self, class L = const Self &>
using BitwiseNotResult = decltype(~static_cast<L (*)()>(nullptr)());

template <class Self, class L = const Self &>
auto bitwise_not(L a) -> BitwiseNotResult<Self, L> {
  return ~a;
}
} // namespace BitwiseNot

// [expr.unary.op]/9
namespace LogicalNot {
template <class Self, class L = const Self &>
using LogicalNotResult = decltype(!static_cast<L (*)()>(nullptr)());

template <class Self, class L = const Self &>
auto logical_not(L a) -> LogicalNotResult<Self, L> {
  return !a;
}
} // namespace LogicalNot

// [expr.pre.incr]
namespace PrefixIncrement {
template <class Self, class L = Self &>
using PrefixIncrementResult = decltype(++static_cast<L (*)()>(nullptr)());

template <class Self, class L = Self &>
auto prefix_increment(L a) -> PrefixIncrementResult<Self, L> {
  return ++a;
}
} // namespace PrefixIncrement

// [expr.post.incr]
namespace PostfixIncrement {
template <class Self, class L = Self &>
using PostfixIncrementResult = decltype(static_cast<L (*)()>(nullptr)()++);

template <class Self, class L = Self &>
auto postfix_increment(L a) -> PostfixIncrementResult<Self, L> {
  return a++;
}
} // namespace PostfixIncrement

// [expr.pre.incr]
namespace PrefixDecrement {
template <class Self, class L = Self &>
using PrefixDecrementResult = decltype(--static_cast<L (*)()>(nullptr)());

template <class Self, class L = Self &>
auto prefix_decrement(L a) -> PrefixDecrementResult<Self, L> {
  return --a;
}
} // namespace PrefixDecrement

// [expr.post.incr]
namespace PostfixDecrement {
template <class Self, class L = Self &>
using PostfixDecrementResult = decltype(static_cast<L (*)()>(nullptr)()--);

template <class Self, class L = Self &>
auto postfix_decrement(L a) -> PostfixDecrementResult<Self, L> {
  return a--;
}
} // namespace PostfixDecrement

// [expr.mul]
namespace Multiplication {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using MultiplicationResult =
    decltype(static_cast<L (*)()>(nullptr)() * static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto multiplication(L a, R b) -> MultiplicationResult<Self, U, L, R> {
  return a * b;
}
} // namespace Multiplication

// [expr.mul]
namespace Division {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using DivisionResult =
    decltype(static_cast<L (*)()>(nullptr)() / static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto division(L a, R b) -> DivisionResult<Self, U, L, R> {
  return a / b;
}
} // namespace Division

// [expr.mul]
namespace Remainder {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using RemainderResult =
    decltype(static_cast<L (*)()>(nullptr)() % static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto remainder(L a, R b) -> RemainderResult<Self, U, L, R> {
  return a % b;
}
} // namespace Remainder

// [expr.add]
namespace Addition {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using AdditionResult =
    decltype(static_cast<L (*)()>(nullptr)() + static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto addition(L a, R b) -> AdditionResult<Self, U, L, R> {
  return a + b;
}
} // namespace Addition

// [expr.add]
namespace Subtraction {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using SubtractionResult =
    decltype(static_cast<L (*)()>(nullptr)() - static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto subtraction(L a, R b) -> SubtractionResult<Self, U, L, R> {
  return a - b;
}
} // namespace Subtraction

// [expr.shift]
namespace LeftShift {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using LeftShiftResult = decltype(static_cast<L (*)()>(nullptr)()
                                 << static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto left_shift(L a, R b) -> LeftShiftResult<Self, U, L, R> {
  return a << b;
}
} // namespace LeftShift

// [expr.shift]
namespace RightShift {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using RightShiftResult = decltype(static_cast<L (*)()>(nullptr)() >>
                                  static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto right_shift(L a, R b) -> RightShiftResult<Self, U, L, R> {
  return a >> b;
}
} // namespace RightShift

// [expr.bit.and]
namespace BitwiseAnd {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using BitwiseAndResult =
    decltype(static_cast<L (*)()>(nullptr)() & static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto bitwise_and(L a, R b) -> BitwiseAndResult<Self, U, L, R> {
  return a & b;
}
} // namespace BitwiseAnd

// [expr.xor]
namespace BitwiseXor {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using BitwiseXorResult =
    decltype(static_cast<L (*)()>(nullptr)() ^ static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto bitwise_xor(L a, R b) -> BitwiseXorResult<Self, U, L, R> {
  return a ^ b;
}
} // namespace BitwiseXor

// [expr.or]
namespace BitwiseOr {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using BitwiseOrResult =
    decltype(static_cast<L (*)()>(nullptr)() | static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto bitwise_or(L a, R b) -> BitwiseOrResult<Self, U, L, R> {
  return a | b;
}
} // namespace BitwiseOr

// [expr.log.and]
namespace LogicalAnd {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using LogicalAndResult = decltype(static_cast<L (*)()>(nullptr)() &&
                                  static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto logical_and(L a, R b) -> LogicalAndResult<Self, U, L, R> {
  return a && b;
}
} // namespace LogicalAnd

// [expr.log.or]
namespace LogicalOr {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using LogicalOrResult = decltype(static_cast<L (*)()>(nullptr)() ||
                                 static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto logical_or(L a, R b) -> LogicalOrResult<Self, U, L, R> {
  return a || b;
}
} // namespace LogicalOr

// [expr.comma]
namespace Comma {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using CommaResult = decltype((static_cast<L (*)()>(nullptr)(),
                              static_cast<R (*)()>(nullptr)()));

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto comma(L a, R b) -> CommaResult<Self, U, L, R> {
  return (a, b);
}
} // namespace Comma

// [expr.mptr.oper]
namespace PointerToMember {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using PointerToMemberResult =
    decltype(static_cast<L (*)()>(nullptr)()->*static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto pointer_to_member(L a, R b) -> PointerToMemberResult<Self, U, L, R> {
  return a->*b;
}
} // namespace PointerToMember

// [expr.sub]
namespace Subscripting {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using SubscriptingResult =
    decltype(static_cast<L (*)()>(nullptr)()[static_cast<R (*)()>(nullptr)()]);

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto subscripting(L a, R b) -> SubscriptingResult<Self, U, L, R> {
  return a[b];
}
} // namespace Subscripting

// [expr.assign]
namespace MultiplicationAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using MultiplicationAssignmentResult =
    decltype(static_cast<L (*)()>(nullptr)() *=
             static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto multiplication_assignment(L a, R b)
    -> MultiplicationAssignmentResult<Self, U, L, R> {
  return a *= b;
}
} // namespace MultiplicationAssignment

// [expr.assign]
namespace DivisionAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using DivisionAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() /=
                                          static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto division_assignment(L a, R b) -> DivisionAssignmentResult<Self, U, L, R> {
  return a /= b;
}
} // namespace DivisionAssignment

// [expr.assign]
namespace RemainderAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using RemainderAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() %=
                                           static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto remainder_assignment(L a, R b)
    -> RemainderAssignmentResult<Self, U, L, R> {
  return a %= b;
}
} // namespace RemainderAssignment

// [expr.assign]
namespace AdditionAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using AdditionAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() +=
                                          static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto addition_assignment(L a, R b) -> AdditionAssignmentResult<Self, U, L, R> {
  return a += b;
}
} // namespace AdditionAssignment

// [expr.assign]
namespace SubtractionAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using SubtractionAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() -=
                                             static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto subtraction_assignment(L a, R b)
    -> SubtractionAssignmentResult<Self, U, L, R> {
  return a -= b;
}
} // namespace SubtractionAssignment

// [expr.assign]
namespace LeftShiftAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using LeftShiftAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() <<=
                                           static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto left_shift_assignment(L a, R b)
    -> LeftShiftAssignmentResult<Self, U, L, R> {
  return a <<= b;
}
} // namespace LeftShiftAssignment

// [expr.assign]
namespace RightShiftAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using RightShiftAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() >>=
                                            static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto right_shift_assignment(L a, R b)
    -> RightShiftAssignmentResult<Self, U, L, R> {
  return a >>= b;
}
} // namespace RightShiftAssignment

// [expr.assign]
namespace BitwiseAndAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using BitwiseAndAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() &=
                                            static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto bitwise_and_assignment(L a, R b)
    -> BitwiseAndAssignmentResult<Self, U, L, R> {
  return a &= b;
}
} // namespace BitwiseAndAssignment

// [expr.assign]
namespace BitwiseXorAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using BitwiseXorAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() ^=
                                            static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto bitwise_xor_assignment(L a, R b)
    -> BitwiseXorAssignmentResult<Self, U, L, R> {
  return a ^= b;
}
} // namespace BitwiseXorAssignment

// [expr.assign]
namespace BitwiseOrAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using BitwiseOrAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() |=
                                           static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto bitwise_or_assignment(L a, R b)
    -> BitwiseOrAssignmentResult<Self, U, L, R> {
  return a |= b;
}
} // namespace BitwiseOrAssignment

// [meta.unary.prop]/9
namespace ConstructibleFrom {
template <class Self, class... Args> void construct(Args &&...args) {
  Self t(static_cast<Args &&>(args)...);
}

namespace optional_clauses {
// impl<M: Cv> ConstructibleFrom<(LvalueRef<M>,)> for i64
//     where M::Object: ConversionFunction<i64>
template <class Self, class Arg>
auto from_class(Arg &&arg) -> typename std::enable_if<
    std::is_scalar<Self>::value &&
    std::is_class<typename std::remove_reference<Arg>::type>::value>::type {
  ConversionFunction::convert<Arg, Self>(static_cast<Arg &&>(arg));
}
} // namespace optional_clauses
} // namespace ConstructibleFrom

// [concept.assignable]
namespace AssignableFrom {
template <class Self, class Rhs> Self &assign_from(Self &lhs, Rhs &&rhs) {
  return lhs = static_cast<Rhs &&>(rhs);
}
} // namespace AssignableFrom

} // namespace cpp2rust_requirements

namespace cpp2rust_concepts {

// [concept.booleantestable]
namespace BooleanTestable {
template <class Self> void check(Self &&a) {
  return (void)cpp2rust_requirements::ConvertibleTo::convert<Self, bool>(
      static_cast<Self &&>(a));
}
} // namespace BooleanTestable

// [concept.equalitycomparable]
namespace WeaklyEqualityComparableWith {
template <class Self, class U = Self> void check(Self &a, U &b) {
  return (void)cpp2rust_requirements::Cpp17EqualityComparable::equal<
             Self, U, const Self &, const U &>(a, b),
         (void)cpp2rust_requirements::NotEqualComparable::not_equal<
             Self, U, const Self &, const U &>(a, b),
         (void)cpp2rust_requirements::Cpp17EqualityComparable::equal<
             U, Self, const U &, const Self &>(b, a),
         (void)cpp2rust_requirements::NotEqualComparable::not_equal<
             U, Self, const U &, const Self &>(b, a);
}
} // namespace WeaklyEqualityComparableWith

// [concept.equalitycomparable]
namespace EqualityComparable {
template <class Self> void check(Self &a) {
  return WeaklyEqualityComparableWith::check<Self, Self>(a, a);
}
} // namespace EqualityComparable

// [concept.equalitycomparable]
namespace EqualityComparableWith {
template <class Self, class U> void check(Self &a, U &b) {
  return EqualityComparable::check<Self>(a), EqualityComparable::check<U>(b),
         WeaklyEqualityComparableWith::check<Self, U>(a, b);
}
} // namespace EqualityComparableWith

// [cmp.concept]
namespace PartiallyOrderedWith {
template <class Self, class U = Self> void check(Self &a, U &b) {
  return (void)cpp2rust_requirements::LessThanComparable::less<
             Self, U, const Self &, const U &>(a, b),
         (void)cpp2rust_requirements::GreaterThanComparable::greater<
             Self, U, const Self &, const U &>(a, b),
         (void)cpp2rust_requirements::LessEqualComparable::less_equal<
             Self, U, const Self &, const U &>(a, b),
         (void)cpp2rust_requirements::GreaterEqualComparable::greater_equal<
             Self, U, const Self &, const U &>(a, b),
         (void)cpp2rust_requirements::LessThanComparable::less<
             U, Self, const U &, const Self &>(b, a),
         (void)cpp2rust_requirements::GreaterThanComparable::greater<
             U, Self, const U &, const Self &>(b, a),
         (void)cpp2rust_requirements::LessEqualComparable::less_equal<
             U, Self, const U &, const Self &>(b, a),
         (void)cpp2rust_requirements::GreaterEqualComparable::greater_equal<
             U, Self, const U &, const Self &>(b, a);
}
} // namespace PartiallyOrderedWith

// [concept.totallyordered]
namespace TotallyOrdered {
template <class Self> void check(Self &a) {
  return EqualityComparable::check<Self>(a),
         PartiallyOrderedWith::check<Self, Self>(a, a);
}
} // namespace TotallyOrdered

// [concept.totallyordered]
namespace TotallyOrderedWith {
template <class Self, class U> void check(Self &a, U &b) {
  return TotallyOrdered::check<Self>(a), TotallyOrdered::check<U>(b),
         EqualityComparableWith::check<Self, U>(a, b),
         PartiallyOrderedWith::check<Self, U>(a, b);
}
} // namespace TotallyOrderedWith

// [iterator.iterators]
namespace CppIterator {
template <class Self, class T> void check(Self &a) {
  return (void)cpp2rust_requirements::Indirection::indirection<Self,
                                                               const Self &>(a),
         (void)cpp2rust_requirements::PrefixIncrement::prefix_increment<Self,
                                                                        Self &>(
             a),
         (void)cpp2rust_requirements::PostfixIncrement::postfix_increment<
             Self, Self &>(a);
}
} // namespace CppIterator

// [input.iterators]
namespace CppInputIterator {
template <class Self, class T> void check(Self &a) {
  return CppIterator::check<Self, T>(a), EqualityComparable::check<Self>(a);
}
} // namespace CppInputIterator

// [output.iterators]
namespace CppOutputIterator {
template <class Self, class T> void check(Self &a) {
  return CppIterator::check<Self, T>(a);
}
} // namespace CppOutputIterator

// [forward.iterators]
namespace CppForwardIterator {
template <class Self, class T> void check(Self &a) {
  return CppInputIterator::check<Self, T>(a);
}
} // namespace CppForwardIterator

// [bidirectional.iterators]
namespace CppBidirectionalIterator {
template <class Self, class T> void check(Self &a) {
  return CppForwardIterator::check<Self, T>(a),
         (void)cpp2rust_requirements::PrefixDecrement::prefix_decrement<Self,
                                                                        Self &>(
             a),
         (void)cpp2rust_requirements::PostfixDecrement::postfix_decrement<
             Self, Self &>(a);
}
} // namespace CppBidirectionalIterator

// [random.access.iterators]
namespace CppRandomAccessIterator {
template <class Self, class T,
          class Difference = decltype(static_cast<char *>(nullptr) -
                                      static_cast<char *>(nullptr))>
void check(Self &a, Difference n) {
  return CppBidirectionalIterator::check<Self, T>(a),
         TotallyOrdered::check<Self>(a),
         (void)cpp2rust_requirements::AdditionAssignment::addition_assignment<
             Self, Difference, Self &, const Difference &>(a, n),
         (void)cpp2rust_requirements::SubtractionAssignment::
             subtraction_assignment<Self, Difference, Self &,
                                    const Difference &>(a, n),
         (void)cpp2rust_requirements::Addition::addition<
             Self, Difference, const Self &, const Difference &>(a, n),
         (void)cpp2rust_requirements::Subtraction::subtraction<
             Self, Difference, const Self &, const Difference &>(a, n),
         (void)cpp2rust_requirements::Subtraction::subtraction<
             Self, Self, const Self &, const Self &>(a, a),
         (void)cpp2rust_requirements::Subscripting::subscripting<
             Self, Difference, const Self &, const Difference &>(a, n);
}
} // namespace CppRandomAccessIterator

} // namespace cpp2rust_concepts

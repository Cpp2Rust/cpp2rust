// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

namespace cpp2rust_requirements {

// [expr.unary.op]/1
namespace Indirection {
template <class Self, class L = const Self &>
using IndirectionResult = decltype(*static_cast<L (*)()>(nullptr)());

template <class Self, class L = const Self &>
auto indirection(L a) -> IndirectionResult<Self, L> {
  return *a;
}
} // namespace Indirection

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

template <class Self, class L = const Self &> void unary_plus(L a) {
  UnaryPlusResult<Self, L> t = +a;
}
} // namespace UnaryPlus

// [expr.unary.op]/8
namespace UnaryMinus {
template <class Self, class L = const Self &>
using UnaryMinusResult = decltype(-static_cast<L (*)()>(nullptr)());

template <class Self, class L = const Self &> void unary_minus(L a) {
  UnaryMinusResult<Self, L> t = -a;
}
} // namespace UnaryMinus

// [expr.unary.op]/10
namespace BitwiseNot {
template <class Self, class L = const Self &>
using BitwiseNotResult = decltype(~static_cast<L (*)()>(nullptr)());

template <class Self, class L = const Self &> void bitwise_not(L a) {
  BitwiseNotResult<Self, L> t = ~a;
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

template <class Self, class L = Self &> void postfix_increment(L a) {
  PostfixIncrementResult<Self, L> t = a++;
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

template <class Self, class L = Self &> void postfix_decrement(L a) {
  PostfixDecrementResult<Self, L> t = a--;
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
void multiplication(L a, R b) {
  MultiplicationResult<Self, U, L, R> t = a * b;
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
void division(L a, R b) {
  DivisionResult<Self, U, L, R> t = a / b;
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
void remainder(L a, R b) {
  RemainderResult<Self, U, L, R> t = a % b;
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
void addition(L a, R b) {
  AdditionResult<Self, U, L, R> t = a + b;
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
void subtraction(L a, R b) {
  SubtractionResult<Self, U, L, R> t = a - b;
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
void left_shift(L a, R b) {
  LeftShiftResult<Self, U, L, R> t = a << b;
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
void right_shift(L a, R b) {
  RightShiftResult<Self, U, L, R> t = a >> b;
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
void bitwise_and(L a, R b) {
  BitwiseAndResult<Self, U, L, R> t = a & b;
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
void bitwise_xor(L a, R b) {
  BitwiseXorResult<Self, U, L, R> t = a ^ b;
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
void bitwise_or(L a, R b) {
  BitwiseOrResult<Self, U, L, R> t = a | b;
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

// [expr.ass]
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

// [expr.ass]
namespace DivisionAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using DivisionAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() /=
                                          static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto division_assignment(L a, R b) -> DivisionAssignmentResult<Self, U, L, R> {
  return a /= b;
}
} // namespace DivisionAssignment

// [expr.ass]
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

// [expr.ass]
namespace AdditionAssignment {
template <class Self, class U = Self, class L = Self &, class R = const U &>
using AdditionAssignmentResult = decltype(static_cast<L (*)()>(nullptr)() +=
                                          static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = Self &, class R = const U &>
auto addition_assignment(L a, R b) -> AdditionAssignmentResult<Self, U, L, R> {
  return a += b;
}
} // namespace AdditionAssignment

// [expr.ass]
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

// [expr.ass]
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

// [expr.ass]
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

// [expr.ass]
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

// [expr.ass]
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

// [expr.ass]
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

} // namespace cpp2rust_requirements

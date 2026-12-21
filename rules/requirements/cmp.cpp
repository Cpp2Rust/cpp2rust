// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include "type.traits.cpp"
#include "utility.requirements.cpp"

namespace cpp2rust_requirements {

// [cmp.concept]
namespace NotEqualComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using NotEqualResult = decltype(static_cast<L (*)()>(nullptr)() !=
                                static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void not_equal(L a, R b) {
  NotEqualResult<Self, U, L, R> t = a != b;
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

// [cmp.concept]
namespace GreaterThanComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using GreaterResult =
    decltype(static_cast<L (*)()>(nullptr)() > static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void greater(L a, R b) {
  GreaterResult<Self, U, L, R> t = a > b;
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
void less_equal(L a, R b) {
  LessEqualResult<Self, U, L, R> t = a <= b;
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
void greater_equal(L a, R b) {
  GreaterEqualResult<Self, U, L, R> t = a >= b;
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

} // namespace cpp2rust_requirements

namespace cpp2rust_concepts {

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

} // namespace cpp2rust_concepts

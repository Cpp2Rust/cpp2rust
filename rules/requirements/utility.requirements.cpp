// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <utility>

#include "type.traits.cpp"

namespace cpp2rust_requirements {

// [utility.arg.requirements] Table 28
namespace Cpp17EqualityComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using EqualResult = decltype(static_cast<L (*)()>(nullptr)() ==
                             static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void equal(L a, R b) {
  EqualResult<Self, U, L, R> t = a == b;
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

// [utility.arg.requirements] Table 29
namespace LessThanComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using Result =
    decltype(static_cast<L (*)()>(nullptr)() < static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
void less(L a, R b) {
  Result<Self, U, L, R> t = a < b;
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

// [swappable.requirements]
namespace Swappable {
template <class Self> void swap(Self &t, Self &u) { return std::swap(t, u); }
} // namespace Swappable

} // namespace cpp2rust_requirements

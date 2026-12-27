// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <compare>

#include "cmp-cxx20.cpp"
#include "utility.requirements.cpp"

namespace cpp2rust_requirements {

// [expos.only.entity]
namespace IsThreeWayComparable {
template <class Self>
using Type = std::bool_constant<std::three_way_comparable<Self>>;

namespace optional_clauses {
// impl<T: ThreeWayComparable> SynthThreeWay<T> for TrueType
template <class Self>
  requires std::three_way_comparable<Self>
void synth_three_way(const Self &a, const Self &b) {
  ThreeWayComparable::three_way<Self>(a, b);
}

// impl<T: LessThanComparable> SynthThreeWay<T> for FalseType
template <class Self>
  requires(!std::three_way_comparable<Self>)
void synth_three_way(const Self &a, const Self &b) {
  LessThanComparable::less<Self, Self, const Self &, const Self &>(a, b);
}
} // namespace optional_clauses
} // namespace IsThreeWayComparable

} // namespace cpp2rust_requirements

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <compare>

#include "src.cpp"

namespace cpp2rust_requirements {

// [cmp.concept]
namespace ThreeWayComparable {
template <class Self>
using Category = decltype(static_cast<const Self &(*)()>(nullptr)() <=>
                          static_cast<const Self &(*)()>(nullptr)());

template <class Self>
auto three_way(const Self &a, const Self &b) -> Category<Self> {
  return a <=> b;
}
} // namespace ThreeWayComparable

// [expr.syn3way]
namespace IsThreeWayComparable {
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
  LessThanComparable::is_less<Self, Self, const Self &, const Self &>(a, b);
}
} // namespace optional_clauses
} // namespace IsThreeWayComparable

} // namespace cpp2rust_requirements

namespace cpp2rust_concepts {

// [cmp.concept]
namespace ThreeWayComparable {
template <class Self> void check(Self &a) {
  return EqualityComparable::check<Self>(a),
         PartiallyOrderedWith::check<Self, Self>(a, a);
}
} // namespace ThreeWayComparable

} // namespace cpp2rust_concepts

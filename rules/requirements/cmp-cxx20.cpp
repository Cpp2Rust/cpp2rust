// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include "cmp.cpp"
#include "concepts.cpp"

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

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include "concepts.cpp"
#include "func.require.cpp"

namespace cpp2rust_concepts {

// [algorithms.requirements]/6
namespace Predicate {
template <class Self, class A> void check(Self &f, A &&a) {
  return BooleanTestable::check<
      cpp2rust_requirements::Invocable::InvocableResult<Self, A>>(
      cpp2rust_requirements::Invocable::invoke<Self, A>(f,
                                                        static_cast<A &&>(a)));
}
} // namespace Predicate

// [algorithms.requirements]/7
namespace BinaryPredicate {
template <class Self, class A1, class A2>
void check(Self &f, A1 &&a1, A2 &&a2) {
  return BooleanTestable::check<
      cpp2rust_requirements::Invocable::InvocableResult<Self, A1, A2>>(
      cpp2rust_requirements::Invocable::invoke<Self, A1, A2>(
          f, static_cast<A1 &&>(a1), static_cast<A2 &&>(a2)));
}
} // namespace BinaryPredicate

} // namespace cpp2rust_concepts

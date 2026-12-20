// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <memory>
#include <utility>

#include "concepts.cpp"
#include "utility.requirements.cpp"

namespace cpp2rust_concepts {

// [allocator.traits.members]/6
namespace Cpp17AllocatorConstruct {
template <class Self, class C, class... Args> void check() {
  return decltype(std::allocator_traits<Self>::construct(
      std::declval<Self &>(), std::declval<C *>(), std::declval<Args>()...))();
}
} // namespace Cpp17AllocatorConstruct

// [allocator.traits.members]/7
namespace Cpp17AllocatorDestroy {
template <class Self, class C> void check() {
  return decltype(std::allocator_traits<Self>::destroy(std::declval<Self &>(),
                                                       std::declval<C *>()))();
}
} // namespace Cpp17AllocatorDestroy

// [allocator.traits]
namespace AllocatorTraits {
template <class Self>
void check(Self &a,
           typename cpp2rust_requirements::Cpp17Allocator::SizeType<Self> n) {
  return CopyConstructible::check<Self>(a),
         (void)cpp2rust_requirements::Cpp17Allocator::DifferenceType<Self>(),
         (void)cpp2rust_requirements::Cpp17Allocator::IsAlwaysEqual<Self>(),
         cpp2rust_requirements::Cpp17Allocator::deallocate<Self>(
             a, cpp2rust_requirements::Cpp17Allocator::allocate<Self>(a, n), n);
}
} // namespace AllocatorTraits

} // namespace cpp2rust_concepts

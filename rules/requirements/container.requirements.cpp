// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <type_traits>

#include "allocator.traits.cpp"

namespace cpp2rust_concepts {

// [container.alloc.reqmts]/2.5
namespace Cpp17EmplaceConstructible {
template <class Self, class A, class... Args> void check() {
  return cpp2rust_requirements::HasConstruct::check<A, Self, Args...>();
}
} // namespace Cpp17EmplaceConstructible

// [container.alloc.reqmts]/2.1
namespace Cpp17DefaultInsertable {
template <class Self, class A> void check() {
  return Cpp17EmplaceConstructible::check<Self, A>();
}
} // namespace Cpp17DefaultInsertable

// [container.alloc.reqmts]/2.3
namespace Cpp17MoveInsertable {
// [forward]: the type of move_if_noexcept
template <class Self>
using MoveIfNoexceptType = typename std::conditional<
    !std::is_nothrow_move_constructible<Self>::value &&
        std::is_copy_constructible<Self>::value,
    const Self &, Self &&>::type;

template <class Self, class A> void check() {
  return Cpp17EmplaceConstructible::check<Self, A, Self &&>(),
         Cpp17EmplaceConstructible::check<Self, A, MoveIfNoexceptType<Self>>();
}
} // namespace Cpp17MoveInsertable

// [container.alloc.reqmts]/2.4
namespace Cpp17CopyInsertable {
template <class Self, class A> void check() {
  return Cpp17MoveInsertable::check<Self, A>(),
         Cpp17EmplaceConstructible::check<Self, A, const Self &>();
}
} // namespace Cpp17CopyInsertable

// [container.alloc.reqmts]/2.6
namespace Cpp17Erasable {
template <class Self, class A> void check() {
  return cpp2rust_requirements::HasDestroy::check<A, Self>();
}
} // namespace Cpp17Erasable

} // namespace cpp2rust_concepts

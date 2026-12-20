// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <type_traits>

#include "type.traits.cpp"

namespace cpp2rust_concepts {

// [container.alloc.reqmts]/2.3
namespace Cpp17MoveInsertable {
// [forward]: the type of move_if_noexcept
template <class Self>
using MoveIfNoexceptType = typename std::conditional<
    !std::is_nothrow_move_constructible<Self>::value &&
        std::is_copy_constructible<Self>::value,
    const Self &, Self &&>::type;

// TODO: construct through allocator_traits<A>::construct.
template <class Self, class A> void check(Self &a) {
  return cpp2rust_requirements::Constructor::construct<Self, Self &&>(
             static_cast<Self &&>(a)),
         cpp2rust_requirements::Constructor::construct<
             Self, MoveIfNoexceptType<Self>>(
             static_cast<MoveIfNoexceptType<Self>>(a));
}
} // namespace Cpp17MoveInsertable

// [container.alloc.reqmts]/2.4
namespace Cpp17CopyInsertable {
template <class Self, class A> void check(Self &a) {
  return Cpp17MoveInsertable::check<Self, A>(a),
         cpp2rust_requirements::Constructor::construct<Self, const Self &>(a);
}
} // namespace Cpp17CopyInsertable

} // namespace cpp2rust_concepts

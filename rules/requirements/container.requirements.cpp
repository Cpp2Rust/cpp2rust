// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <memory>
#include <new>
#include <type_traits>
#include <utility>

#include "allocator.traits.cpp"

namespace cpp2rust_concepts {

// [container.alloc.reqmts]/2.1
namespace Cpp17DefaultInsertable {
template <class Self, class A> void check() {
  return Cpp17AllocatorConstruct::check<A, Self>();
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
  return (void)cpp2rust_requirements::IsNothrowMoveConstructible::Type<Self>(),
         (void)cpp2rust_requirements::IsCopyConstructible::Type<Self>(),
         Cpp17AllocatorConstruct::check<A, Self, Self &&>(),
         Cpp17AllocatorConstruct::check<A, Self, MoveIfNoexceptType<Self>>();
}
} // namespace Cpp17MoveInsertable

// [container.alloc.reqmts]/2.4
namespace Cpp17CopyInsertable {
template <class Self, class A> void check() {
  return Cpp17MoveInsertable::check<Self, A>(),
         Cpp17AllocatorConstruct::check<A, Self, const Self &>();
}
} // namespace Cpp17CopyInsertable

// [container.alloc.reqmts]/2.6
namespace Cpp17Erasable {
template <class Self, class A> void check() {
  return Cpp17AllocatorDestroy::check<A, Self>();
}
} // namespace Cpp17Erasable

} // namespace cpp2rust_concepts

namespace cpp2rust_requirements {

// [container.alloc.reqmts]/2.5, [allocator.traits.members]/6:
// a.construct(p, args...) if it is well-formed, and construct_at(p, args...)
// otherwise.
namespace Cpp17EmplaceConstructible {
template <class A, class C, class... Args> struct HasConstruct {
  template <class B>
  static auto test(B *b, C *p)
      -> decltype(void(b->construct(p, std::declval<Args>()...)),
                  std::true_type());
  template <class B> static std::false_type test(...);

  static constexpr bool value = decltype(test<A>(nullptr, nullptr))::value;
};

// std::allocator has construct until C++20, which does the same as
// construct_at.
template <class T, class C, class... Args>
struct HasConstruct<std::allocator<T>, C, Args...> : std::false_type {};

namespace optional_members {
template <class Self, class A, class... Args>
auto emplace_construct(A &a, Self *p, Args &&...args) ->
    typename std::enable_if<HasConstruct<A, Self, Args...>::value>::type {
  return (void)a.construct(p, static_cast<Args &&>(args)...);
}

template <class Self, class A, class... Args>
auto emplace_construct(A &a, Self *p, Args &&...args) ->
    typename std::enable_if<!HasConstruct<A, Self, Args...>::value>::type {
  return (void)::new (static_cast<void *>(p))
      Self(static_cast<Args &&>(args)...);
}
} // namespace optional_members

namespace optional_clauses {
template <class Self, class A, class... Args> void allocator(A &a) {
  static_cast<void>(a);
}
} // namespace optional_clauses
} // namespace Cpp17EmplaceConstructible

} // namespace cpp2rust_requirements

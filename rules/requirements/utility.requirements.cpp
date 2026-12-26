// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <memory>
#include <type_traits>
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

// [allocator.requirements.general]
namespace Cpp17Allocator {
template <class Self> using ValueType = typename Self::value_type;

template <class Self>
using DifferenceType = typename std::allocator_traits<Self>::difference_type;

template <class Self>
using SizeType = typename std::allocator_traits<Self>::size_type;

template <class Self>
using PropagateOnContainerCopyAssignment = typename std::allocator_traits<
    Self>::propagate_on_container_copy_assignment::type;

template <class Self>
using PropagateOnContainerMoveAssignment = typename std::allocator_traits<
    Self>::propagate_on_container_move_assignment::type;

template <class Self>
using PropagateOnContainerSwap =
    typename std::allocator_traits<Self>::propagate_on_container_swap::type;

template <class Self>
using IsAlwaysEqual =
    typename std::allocator_traits<Self>::is_always_equal::type;

template <class Self>
auto allocate(Self &a, SizeType<Self> n) -> ValueType<Self> * {
  return a.allocate(n);
}

template <class Self>
void deallocate(Self &a, ValueType<Self> *p, SizeType<Self> n) {
  return (void)a.deallocate(p, n);
}

// The provided methods of the trait, overridden if the class has the member.
namespace optional_members {
template <class Self>
auto allocate_hint(Self &a, SizeType<Self> n, const void *hint)
    -> decltype(static_cast<ValueType<Self> *>(a.allocate(n, hint))) {
  return a.allocate(n, hint);
}

template <class Self>
auto max_size(const Self &a)
    -> decltype(static_cast<SizeType<Self>>(a.max_size())) {
  return a.max_size();
}

template <class Self>
auto select_on_container_copy_construction(const Self &a) -> decltype(void(
    static_cast<Self>(a.select_on_container_copy_construction()))) {
  Self selected(a.select_on_container_copy_construction());
}
} // namespace optional_members
} // namespace Cpp17Allocator

// [allocator.traits.members]/6: a.construct(p, args...) if it is well-formed,
// and construct_at(p, args...) otherwise.
namespace Cpp17AllocatorConstruct {
namespace optional_members {
template <class Self, class C, class... Args>
auto construct(Self &a, C *p, Args &&...args)
    -> decltype(void(a.construct(p, static_cast<Args &&>(args)...))) {
  return (void)a.construct(p, static_cast<Args &&>(args)...);
}

template <class Self, class C, class... Args>
auto construct_at(Self &a, Args &&...args) ->
    typename std::enable_if<std::is_constructible<C, Args...>::value>::type {
  C t(static_cast<Args &&>(args)...);
}
} // namespace optional_members

namespace optional_clauses {
// impl<T, C: Constructor<Args>> Cpp17AllocatorConstruct<C, Args>
//     for CxxAllocator<T>
template <class Self, class C, class... Args>
auto constructor(Args &&...args) ->
    typename std::enable_if<std::is_constructible<C, Args...>::value>::type {
  Constructor::construct<C, Args...>(static_cast<Args &&>(args)...);
}
} // namespace optional_clauses
} // namespace Cpp17AllocatorConstruct

// [allocator.traits.members]/7: a.destroy(p) if it is well-formed, and
// destroy_at(p) otherwise.
namespace Cpp17AllocatorDestroy {
namespace optional_members {
template <class Self, class C>
auto destroy(Self &a, C *p) -> decltype(void(a.destroy(p))) {
  return (void)a.destroy(p);
}
} // namespace optional_members
} // namespace Cpp17AllocatorDestroy

} // namespace cpp2rust_requirements

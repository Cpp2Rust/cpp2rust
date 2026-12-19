// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <type_traits>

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

// [allocator.requirements.general]
namespace Cpp17Allocator {
template <class Self> using ValueType = typename Self::value_type;

template <class Self, class = void> struct DifferenceTypeOf {
  using type = decltype(static_cast<ValueType<Self> *>(nullptr) -
                        static_cast<ValueType<Self> *>(nullptr));
};
template <class Self>
struct DifferenceTypeOf<
    Self,
    decltype(void(static_cast<typename Self::difference_type *>(nullptr)))> {
  using type = typename Self::difference_type;
};
template <class Self>
using DifferenceType = typename DifferenceTypeOf<Self>::type;

template <class Self, class = void> struct SizeTypeOf {
  using type = typename std::make_unsigned<DifferenceType<Self>>::type;
};
template <class Self>
struct SizeTypeOf<Self, decltype(void(static_cast<typename Self::size_type *>(
                            nullptr)))> {
  using type = typename Self::size_type;
};
template <class Self> using SizeType = typename SizeTypeOf<Self>::type;

template <class Self, class = void>
struct CopyAssignmentOf : std::false_type {};
template <class Self>
struct CopyAssignmentOf<
    Self, decltype(void(Self::propagate_on_container_copy_assignment::value))>
    : std::integral_constant<
          bool, Self::propagate_on_container_copy_assignment::value> {};
template <class Self>
using PropagateOnContainerCopyAssignment =
    typename CopyAssignmentOf<Self>::type;

template <class Self, class = void>
struct MoveAssignmentOf : std::false_type {};
template <class Self>
struct MoveAssignmentOf<
    Self, decltype(void(Self::propagate_on_container_move_assignment::value))>
    : std::integral_constant<
          bool, Self::propagate_on_container_move_assignment::value> {};
template <class Self>
using PropagateOnContainerMoveAssignment =
    typename MoveAssignmentOf<Self>::type;

template <class Self, class = void> struct SwapOf : std::false_type {};
template <class Self>
struct SwapOf<Self, decltype(void(Self::propagate_on_container_swap::value))>
    : std::integral_constant<bool, Self::propagate_on_container_swap::value> {};
template <class Self>
using PropagateOnContainerSwap = typename SwapOf<Self>::type;

template <class Self, class = void>
struct AlwaysEqualOf
    : std::integral_constant<bool, std::is_empty<Self>::value> {};
template <class Self>
struct AlwaysEqualOf<Self, decltype(void(Self::is_always_equal::value))>
    : std::integral_constant<bool, Self::is_always_equal::value> {};
template <class Self> using IsAlwaysEqual = typename AlwaysEqualOf<Self>::type;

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
auto select_on_container_copy_construction(const Self &a)
    -> decltype(static_cast<Self>(a.select_on_container_copy_construction())) {
  return a.select_on_container_copy_construction();
}
} // namespace optional_members
} // namespace Cpp17Allocator

// [allocator.requirements.general]: a.construct(c, args)
namespace Cpp17AllocatorConstruct {
template <class Self, class C, class... Args>
void construct(Self &a, C *p, Args &&...args) {
  return (void)a.construct(p, static_cast<Args &&>(args)...);
}
} // namespace Cpp17AllocatorConstruct

// [allocator.requirements.general]: a.destroy(c)
namespace Cpp17AllocatorDestroy {
template <class Self, class C> void destroy(Self &a, C *p) {
  return (void)a.destroy(p);
}
} // namespace Cpp17AllocatorDestroy

} // namespace cpp2rust_requirements

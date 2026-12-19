// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <type_traits>

#include "type.traits.cpp"
#include "utility.requirements.cpp"

namespace cpp2rust_requirements {

// [allocator.traits.members]/6: whether a.construct(p, args...) is well-formed
namespace HasConstruct {
template <class Void, class Self, class C, class... Args>
struct Member : std::false_type {};
template <class Self, class C, class... Args>
struct Member<decltype(void(static_cast<Self &(*)()>(nullptr)().construct(
                  static_cast<C *>(nullptr),
                  static_cast<Args && (*)()>(nullptr)()...))),
              Self, C, Args...> : std::true_type {};

template <class Self, class C, class... Args>
using Type = typename Member<void, Self, C, Args...>::type;

namespace optional_clauses {
// impl<A: Cpp17AllocatorConstruct<C, Args>> ConstructWith<A, C, Args>
//     for TrueType
template <class Self, class C, class... Args>
auto construct_with(Self &a, C *p, Args &&...args) ->
    typename std::enable_if<Type<Self, C, Args...>::value>::type {
  Cpp17AllocatorConstruct::construct<Self, C, Args...>(
      a, p, static_cast<Args &&>(args)...);
}

// impl<A, C: Constructor<Args>> ConstructWith<A, C, Args> for FalseType
template <class Self, class C, class... Args>
auto construct_at(Self &, C *, Args &&...args) ->
    typename std::enable_if<!Type<Self, C, Args...>::value>::type {
  Constructor::constructor<C, Args...>(static_cast<Args &&>(args)...);
}
} // namespace optional_clauses
} // namespace HasConstruct

// [allocator.traits.members]/7: whether a.destroy(p) is well-formed
namespace HasDestroy {
template <class Void, class Self, class C> struct Member : std::false_type {};
template <class Self, class C>
struct Member<decltype(void(static_cast<Self &(*)()>(nullptr)().destroy(
                  static_cast<C *>(nullptr)))),
              Self, C> : std::true_type {};

template <class Self, class C>
using Type = typename Member<void, Self, C>::type;

namespace optional_clauses {
// impl<A: Cpp17AllocatorDestroy<C>> DestroyWith<A, C> for TrueType
template <class Self, class C>
auto destroy_with(Self &a, C *p) ->
    typename std::enable_if<Type<Self, C>::value>::type {
  Cpp17AllocatorDestroy::destroy<Self, C>(a, p);
}
} // namespace optional_clauses
} // namespace HasDestroy

} // namespace cpp2rust_requirements

namespace cpp2rust_concepts {

// [allocator.traits.members]/6
namespace HasConstruct {
template <class Self, class C, class... Args> void check() {
  return (void)cpp2rust_requirements::HasConstruct::Type<Self, C, Args...>();
}
} // namespace HasConstruct

// [allocator.traits.members]/7
namespace HasDestroy {
template <class Self, class C> void check() {
  return (void)cpp2rust_requirements::HasDestroy::Type<Self, C>();
}
} // namespace HasDestroy

// [allocator.traits]
namespace AllocatorTraits {
template <class Self>
void check(Self &a,
           typename cpp2rust_requirements::Cpp17Allocator::SizeType<Self> n) {
  return (void)cpp2rust_requirements::Cpp17Allocator::DifferenceType<Self>(),
         (void)cpp2rust_requirements::Cpp17Allocator::IsAlwaysEqual<Self>(),
         cpp2rust_requirements::Cpp17Allocator::deallocate<Self>(
             a, cpp2rust_requirements::Cpp17Allocator::allocate<Self>(a, n), n);
}
} // namespace AllocatorTraits

} // namespace cpp2rust_concepts

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <new>
#include <type_traits>

#include "cmp.cpp"
#include "type.traits.cpp"
#include "utility.requirements.cpp"

namespace cpp2rust_requirements {

// [concept.assignable]
namespace AssignableFrom {
template <class Self, class Rhs> Self &assign_from(Self &lhs, Rhs &&rhs) {
  return lhs = static_cast<Rhs &&>(rhs);
}
} // namespace AssignableFrom

// [concept.constructible]
namespace ConstructibleFrom {
template <class Self, class... Args>
auto construct_from(Self *p, Args &&...args) ->
    typename std::enable_if<std::is_nothrow_destructible<Self>::value>::type {
  return (void)::new (static_cast<void *>(p))
      Self(static_cast<Args &&>(args)...);
}
} // namespace ConstructibleFrom

} // namespace cpp2rust_requirements

namespace cpp2rust_concepts {

// [concept.destructible]
namespace Destructible {
template <class Self>
auto check() ->
    typename std::enable_if<std::is_nothrow_destructible<Self>::value>::type {}
} // namespace Destructible

// [concept.moveconstructible]
namespace MoveConstructible {
template <class Self> void check(Self &a) {
  return Destructible::check<Self>(),
         cpp2rust_requirements::Constructor::construct<Self, Self &&>(
             static_cast<Self &&>(a));
}
} // namespace MoveConstructible

// [concept.copyconstructible]
namespace CopyConstructible {
template <class Self> void check(Self &a) {
  return MoveConstructible::check<Self>(a),
         cpp2rust_requirements::Constructor::construct<Self, const Self &>(a);
}
} // namespace CopyConstructible

// [concept.booleantestable]
namespace BooleanTestable {
template <class Self> void check(Self &&a) {
  return (void)cpp2rust_requirements::ConvertibleTo::convert<Self, bool>(
      static_cast<Self &&>(a));
}
} // namespace BooleanTestable

// [concept.equalitycomparable]
namespace WeaklyEqualityComparableWith {
template <class Self, class U = Self> void check(Self &a, U &b) {
  return (void)cpp2rust_requirements::Cpp17EqualityComparable::equal<
             Self, U, const Self &, const U &>(a, b),
         (void)cpp2rust_requirements::NotEqualComparable::not_equal<
             Self, U, const Self &, const U &>(a, b),
         (void)cpp2rust_requirements::Cpp17EqualityComparable::equal<
             U, Self, const U &, const Self &>(b, a),
         (void)cpp2rust_requirements::NotEqualComparable::not_equal<
             U, Self, const U &, const Self &>(b, a);
}
} // namespace WeaklyEqualityComparableWith

// [concept.equalitycomparable]
namespace EqualityComparable {
template <class Self> void check(Self &a) {
  return WeaklyEqualityComparableWith::check<Self, Self>(a, a);
}
} // namespace EqualityComparable

// [concept.equalitycomparable]
namespace EqualityComparableWith {
template <class Self, class U> void check(Self &a, U &b) {
  return EqualityComparable::check<Self>(a), EqualityComparable::check<U>(b),
         WeaklyEqualityComparableWith::check<Self, U>(a, b);
}
} // namespace EqualityComparableWith

// [concept.totallyordered]
namespace TotallyOrdered {
template <class Self> void check(Self &a) {
  return EqualityComparable::check<Self>(a),
         PartiallyOrderedWith::check<Self, Self>(a, a);
}
} // namespace TotallyOrdered

// [concept.totallyordered]
namespace TotallyOrderedWith {
template <class Self, class U> void check(Self &a, U &b) {
  return TotallyOrdered::check<Self>(a), TotallyOrdered::check<U>(b),
         EqualityComparableWith::check<Self, U>(a, b),
         PartiallyOrderedWith::check<Self, U>(a, b);
}
} // namespace TotallyOrderedWith

} // namespace cpp2rust_concepts

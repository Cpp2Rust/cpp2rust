// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <iterator>

#include "concepts.cpp"
#include "expr.compound.cpp"

namespace cpp2rust_requirements {

// [iterator.traits]
namespace IteratorTraits {
template <class Self>
using DifferenceType = typename std::iterator_traits<Self>::difference_type;

template <class Self>
using ValueType = typename std::iterator_traits<Self>::value_type;

template <class Self>
using Pointer = typename std::iterator_traits<Self>::pointer;

template <class Self>
using Reference = typename std::iterator_traits<Self>::reference;

template <class Self>
using IteratorCategory = typename std::iterator_traits<Self>::iterator_category;
} // namespace IteratorTraits

} // namespace cpp2rust_requirements

namespace cpp2rust_concepts {

// [iterator.iterators]
namespace CppIterator {
template <class Self, class T> void check(Self &a) {
  return CopyConstructible::check<Self>(a),
         cpp2rust_requirements::Swappable::swap<Self>(a, a),
         (void)cpp2rust_requirements::Indirection::indirection<Self,
                                                               const Self &>(a),
         (void)cpp2rust_requirements::PrefixIncrement::prefix_increment<Self,
                                                                        Self &>(
             a),
         (void)cpp2rust_requirements::PostfixIncrement::postfix_increment<
             Self, Self &>(a);
}
} // namespace CppIterator

// [input.iterators]
namespace CppInputIterator {
template <class Self, class T> void check(Self &a) {
  return CppIterator::check<Self, T>(a), EqualityComparable::check<Self>(a);
}
} // namespace CppInputIterator

// [output.iterators]
namespace CppOutputIterator {
template <class Self, class T> void check(Self &a) {
  return CppIterator::check<Self, T>(a);
}
} // namespace CppOutputIterator

// [forward.iterators]
namespace CppForwardIterator {
template <class Self, class T> void check(Self &a) {
  return CppInputIterator::check<Self, T>(a),
         DefaultConstructible::check<Self>();
}
} // namespace CppForwardIterator

// [bidirectional.iterators]
namespace CppBidirectionalIterator {
template <class Self, class T> void check(Self &a) {
  return CppForwardIterator::check<Self, T>(a),
         (void)cpp2rust_requirements::PrefixDecrement::prefix_decrement<Self,
                                                                        Self &>(
             a),
         (void)cpp2rust_requirements::PostfixDecrement::postfix_decrement<
             Self, Self &>(a);
}
} // namespace CppBidirectionalIterator

// [random.access.iterators]
namespace CppRandomAccessIterator {
template <class Self, class T,
          class Difference = decltype(static_cast<char *>(nullptr) -
                                      static_cast<char *>(nullptr))>
void check(Self &a, Difference n) {
  return CppBidirectionalIterator::check<Self, T>(a),
         TotallyOrdered::check<Self>(a),
         (void)cpp2rust_requirements::AdditionAssignment::addition_assignment<
             Self, Difference, Self &, const Difference &>(a, n),
         (void)cpp2rust_requirements::SubtractionAssignment::
             subtraction_assignment<Self, Difference, Self &,
                                    const Difference &>(a, n),
         (void)cpp2rust_requirements::Addition::addition<
             Self, Difference, const Self &, const Difference &>(a, n),
         (void)cpp2rust_requirements::Subtraction::subtraction<
             Self, Difference, const Self &, const Difference &>(a, n),
         (void)cpp2rust_requirements::Subtraction::subtraction<
             Self, Self, const Self &, const Self &>(a, a),
         (void)cpp2rust_requirements::Subscripting::subscripting<
             Self, Difference, const Self &, const Difference &>(a, n);
}
} // namespace CppRandomAccessIterator

} // namespace cpp2rust_concepts

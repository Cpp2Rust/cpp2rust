// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

namespace cpp2rust_requirements {

// [meta.rel]/5: To test() { return declval<From>(); }
namespace ConvertibleTo {
template <class Self, class To> To convert(Self &&from) {
  return static_cast<Self &&>(from);
}
} // namespace ConvertibleTo

// [utility.arg.requirements] Table 28
namespace Cpp17EqualityComparable {
template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
using EqualResult = decltype(static_cast<L (*)()>(nullptr)() ==
                             static_cast<R (*)()>(nullptr)());

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
auto equal(L a, R b) -> decltype(a == b) {
  return a == b;
}

template <class Self, class U = Self, class L = const Self &,
          class R = const U &>
bool is_equal(L a, R b) {
  return ConvertibleTo::convert<decltype(a == b), bool>(a == b);
}
} // namespace Cpp17EqualityComparable

// [iterator.cpp17]
namespace Indirection {
template <class Self> auto indirection(Self &it) -> decltype(*it) {
  return *it;
}

template <class Self>
using IndirectionResult = decltype(*static_cast<Self &(*)()>(nullptr)());
} // namespace Indirection

// [meta.unary.prop]/9
namespace ConstructibleFrom {
template <class Self, class... Args> void construct(Args &&...args) {
  Self t(static_cast<Args &&>(args)...);
}
} // namespace ConstructibleFrom

// [concept.assignable]
namespace AssignableFrom {
template <class Self, class Rhs> Self &assign_from(Self &lhs, Rhs &&rhs) {
  return lhs = static_cast<Rhs &&>(rhs);
}
} // namespace AssignableFrom

} // namespace cpp2rust_requirements

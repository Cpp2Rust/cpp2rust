// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

namespace cpp2rust_requirements {

// [meta.rel]/5: To test() { return declval<From>(); }
namespace ConvertibleTo {
template <class Self, class To> To convert(Self &&from) {
  return static_cast<Self &&>(from);
}
} // namespace ConvertibleTo

// [concept.booleantestable]
namespace BooleanTestable {
template <class Self> bool test(Self &&t) {
  return ConvertibleTo::convert<Self, bool>(static_cast<Self &&>(t));
}
} // namespace BooleanTestable

// [utility.arg.requirements] Table 28
namespace Cpp17EqualityComparable {
template <class Self, class U = Self>
auto equal(const Self &a, const U &b) -> decltype(a == b) {
  return a == b;
}

template <class Self, class U = Self> bool is_equal(const Self &a, const U &b) {
  return BooleanTestable::test(a == b);
}
} // namespace Cpp17EqualityComparable

// [meta.unary.prop]/9
namespace ConstructibleFrom {
template <class Self, class... Args> void construct(Args &&...args) {
  Self t(static_cast<Args &&>(args)...);
}
} // namespace ConstructibleFrom

// [concept.assignable]
namespace AssignableFrom {
template <class Self, class Rhs> void assign_from(Self &lhs, Rhs &&rhs) {
  lhs = static_cast<Rhs &&>(rhs);
}
} // namespace AssignableFrom

} // namespace cpp2rust_requirements

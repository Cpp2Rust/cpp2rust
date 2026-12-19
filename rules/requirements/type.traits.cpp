// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <type_traits>

#include "class.conv.cpp"

namespace cpp2rust_requirements {

// [meta.rel]/5: To test() { return declval<From>(); }
namespace ConvertibleTo {
template <class Self, class To> void convert(Self &&from) {
  To t = static_cast<Self &&>(from);
}
} // namespace ConvertibleTo

// [meta.unary.prop]/9
namespace Constructor {
template <class Self, class... Args> void constructor(Args &&...args) {
  Self t(static_cast<Args &&>(args)...);
}

namespace optional_clauses {
// impl<M: Cv> Constructor<(LvalueRef<M>,)> for i64
//     where M::Object: ConversionFunction<i64>
template <class Self, class Arg>
auto from_class(Arg &&arg) -> typename std::enable_if<
    std::is_scalar<Self>::value &&
    std::is_class<typename std::remove_reference<Arg>::type>::value>::type {
  ConversionFunction::convert<Arg, Self>(static_cast<Arg &&>(arg));
}
} // namespace optional_clauses
} // namespace Constructor

} // namespace cpp2rust_requirements

namespace cpp2rust_concepts {

// [concept.constructible]
namespace ConstructibleFrom {
template <class Self, class... Args> void check(Args &&...args) {
  return cpp2rust_requirements::Constructor::constructor<Self, Args...>(
      static_cast<Args &&>(args)...);
}
} // namespace ConstructibleFrom

} // namespace cpp2rust_concepts

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <compare>
#include <type_traits>

namespace cpp2rust_requirements {

// [cmp.concept]
namespace IsThreeWayComparable {
template <class Self>
using Type = std::bool_constant<std::three_way_comparable<Self>>;
} // namespace IsThreeWayComparable

} // namespace cpp2rust_requirements

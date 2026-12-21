// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

namespace cpp2rust_requirements {

// [over.ref]
namespace ClassMemberAccess {
template <class Self, class L = const Self &>
using ClassMemberAccessResult =
    decltype(static_cast<L (*)()>(nullptr)().operator->());

template <class Self, class L = const Self &>
auto class_member_access(L a) -> ClassMemberAccessResult<Self, L> {
  return a.operator->();
}
} // namespace ClassMemberAccess

} // namespace cpp2rust_requirements

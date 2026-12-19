// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

namespace cpp2rust_requirements {

// [class.conv.fct], [dcl.init.general]/16.6.3
namespace ConversionFunction {
template <class Self, class To>
auto convert(Self &&from)
    -> decltype(void(static_cast<To>(static_cast<Self &&>(from)))) {
  To t(static_cast<Self &&>(from));
}
} // namespace ConversionFunction

} // namespace cpp2rust_requirements

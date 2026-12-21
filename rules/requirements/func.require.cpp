// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

namespace cpp2rust_requirements {

// [func.require]/1.7: INVOKE(f, args...) is f(args...)
namespace Invocable {
template <class Self, class... Args>
using InvocableResult = decltype(static_cast<Self &(*)()>(nullptr)()(
    static_cast<Args (*)()>(nullptr)()...));

template <class Self, class... Args>
auto invoke(Self &f, Args &&...args) -> InvocableResult<Self, Args...> {
  return f(static_cast<Args &&>(args)...);
}
} // namespace Invocable

} // namespace cpp2rust_requirements

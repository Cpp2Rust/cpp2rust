// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <memory>
#include <type_traits>
#include <utility>

template <typename T1>
typename std::enable_if<std::is_array<T1>::value, std::unique_ptr<T1>>::type
f1(std::size_t a0) {
  return std::make_unique<T1>(a0);
}

template <typename T1, typename... T2> std::unique_ptr<T1> f8(T2 &&...a0) {
  return std::make_unique<T1>(std::forward<T2>(a0)...);
}

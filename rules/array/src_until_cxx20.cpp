// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <array>

template <typename T1, std::size_t T2>
bool f15(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 < a1;
}

template <typename T1, std::size_t T2>
bool f16(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 > a1;
}

template <typename T1, std::size_t T2>
bool f17(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 <= a1;
}

template <typename T1, std::size_t T2>
bool f18(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 >= a1;
}

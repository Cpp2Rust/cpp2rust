// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <array>
#include <compare>

template <typename T1, std::size_t T2>
bool f20(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 < a1;
}

template <typename T1, std::size_t T2>
bool f21(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 > a1;
}

template <typename T1, std::size_t T2>
bool f22(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 <= a1;
}

template <typename T1, std::size_t T2>
bool f23(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 >= a1;
}

template <typename T1, std::size_t T2>
auto f24(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1)
    -> decltype(a0 <=> a1) {
  return a0 <=> a1;
}

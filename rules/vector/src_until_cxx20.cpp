// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <memory>
#include <vector>

template <typename T1, typename T2 = std::allocator<T1>>
bool f127(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 != a1;
}

template <typename T1, typename T2 = std::allocator<T1>>
bool f128(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 < a1;
}

template <typename T1, typename T2 = std::allocator<T1>>
bool f129(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 > a1;
}

template <typename T1, typename T2 = std::allocator<T1>>
bool f130(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 <= a1;
}

template <typename T1, typename T2 = std::allocator<T1>>
bool f131(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 >= a1;
}

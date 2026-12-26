// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <compare>
#include <memory>
#include <vector>

template <typename T1, typename T2 = std::allocator<T1>>
bool f132(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 != a1;
}

template <typename T1, typename T2 = std::allocator<T1>>
bool f133(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 < a1;
}

template <typename T1, typename T2 = std::allocator<T1>>
bool f134(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 > a1;
}

template <typename T1, typename T2 = std::allocator<T1>>
bool f135(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 <= a1;
}

template <typename T1, typename T2 = std::allocator<T1>>
bool f136(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1) {
  return a0 >= a1;
}

template <typename T1, typename T2 = std::allocator<T1>>
auto f137(const std::vector<T1, T2> &a0, const std::vector<T1, T2> &a1)
    -> decltype(a0 <=> a1) {
  return a0 <=> a1;
}

template <typename T1, typename T2 = std::allocator<T1>, typename T3>
std::size_t f150(std::vector<T1, T2> &a0, const T3 &a1) {
  return std::erase(a0, a1);
}

template <typename T1, typename T2 = std::allocator<T1>, typename T3>
std::size_t f156(std::vector<T1, T2> &a0, T3 a1) {
  return std::erase_if(a0, a1);
}

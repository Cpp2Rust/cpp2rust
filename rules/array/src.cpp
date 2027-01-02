// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <array>

template <typename T1, std::size_t T2> using t1 = std::array<T1, T2>;

template <typename T1, std::size_t T2>
using t2 = typename std::array<T1, T2>::size_type;

template <typename T1, std::size_t T2>
using t3 = typename std::array<T1, T2>::value_type;

template <typename T1, std::size_t T2>
using t4 = typename std::array<T1, T2>::pointer;

template <typename T1, std::size_t T2>
using t5 = typename std::array<T1, T2>::const_pointer;

template <std::size_t T1, typename T2, std::size_t T3>
using t6 = typename std::tuple_element<T1, std::array<T2, T3>>::type;

template <typename T1, std::size_t T2>
const T1 *f1(const std::array<T1, T2> &o) {
  return o.data();
}

template <typename T1, std::size_t T2>
std::size_t f2(const std::array<T1, T2> &o) {
  return o.size();
}

template <typename T1, std::size_t T2> T1 *f3(std::array<T1, T2> &o) {
  return o.data();
}

template <typename T1, std::size_t T2>
std::array<T1, T2> f4(std::array<T1, T2> &&o) {
  return std::array<T1, T2>(std::move(o));
}

template <typename T1, std::size_t T2>
std::array<T1, T2> &f5(std::array<T1, T2> &dst, std::array<T1, T2> &&src) {
  return dst = std::move(src);
}

template <typename T1, std::size_t T2>
std::array<T1, T2> f6(const std::array<T1, T2> &o) {
  return std::array<T1, T2>(o);
}

template <typename T1, std::size_t T2>
std::array<T1, T2> &f7(std::array<T1, T2> &dst, const std::array<T1, T2> &src) {
  return dst = src;
}

template <typename T1, std::size_t T2> std::array<T1, T2> f8(T1 (&&a0)[T2]) {
  return std::array<T1, T2>{a0};
}

template <std::size_t T1, typename T2, std::size_t T3>
T2 &f9(std::array<T2, T3> &a0) {
  return std::get<T1>(a0);
}

template <std::size_t T1, typename T2, std::size_t T3>
const T2 &f10(const std::array<T2, T3> &a0) {
  return std::get<T1>(a0);
}

template <std::size_t T1, typename T2, std::size_t T3>
T2 &&f11(std::array<T2, T3> &&a0) {
  return std::get<T1>(std::move(a0));
}

template <std::size_t T1, typename T2, std::size_t T3>
const T2 &&f12(const std::array<T2, T3> &&a0) {
  return std::get<T1>(std::move(a0));
}

template <typename T1, std::size_t T2>
bool f13(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 == a1;
}

template <typename T1, std::size_t T2>
bool f14(const std::array<T1, T2> &a0, const std::array<T1, T2> &a1) {
  return a0 != a1;
}

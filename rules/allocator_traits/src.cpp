// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <memory>

template <typename T2, typename T1 = typename T2::value_type>
using t1 = typename std::allocator_traits<T2>::value_type;

template <typename T1> using t2 = typename std::allocator_traits<T1>::size_type;

template <typename T1>
using t3 = typename std::allocator_traits<T1>::difference_type;

template <typename T1> std::size_t f1(const T1 &a0) {
  return std::allocator_traits<T1>::max_size(a0);
}

template <typename T1> T1 f2(const T1 &a0) {
  return std::allocator_traits<T1>::select_on_container_copy_construction(a0);
}

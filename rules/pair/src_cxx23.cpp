// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <type_traits>
#include <utility>

template <
    typename T1, typename T2, typename T3, typename T4,
    typename = typename std::enable_if<!(std::is_same<T1, T3>::value &&
                                         std::is_same<T2, T4>::value)>::type>
std::pair<T1, T2> f34(std::pair<T3, T4> &a0) {
  return std::pair<T1, T2>(a0);
}

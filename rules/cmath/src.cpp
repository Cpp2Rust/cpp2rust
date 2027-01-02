// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cmath>

// Since libc++ 21, abs(int) is a template, which is chosen when the function of
// C is not visible. Elsewhere, it is the function of C, which has a rule in
// cstdlib.
#if defined(_LIBCPP_VERSION) && _LIBCPP_VERSION >= 210000
int f1(int x) { return std::abs<>(x); }
#endif

long f2(long x) { return std::abs(x); }

long long f3(long long x) { return std::abs(x); }

double f4(double x) { return std::log2(x); }

double f5(int x) { return std::log2(x); }

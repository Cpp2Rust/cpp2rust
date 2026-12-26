// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iterator>
#include <streambuf>
#include <string>

using t1 = std::string;
using t4 = std::basic_string<char>;
typedef std::string::size_type t3;
using t5 = std::string::reference;
using t6 = std::string::const_reference;
typedef std::string::value_type t7;

std::string f1(const std::string &s, std::size_t pos, std::size_t count) {
  return s.substr(pos, count);
}

std::size_t f2(const std::string &s) { return s.size(); }

std::string f3(const std::string &a, const char *b) { return a + b; }

std::string &f4(std::string &s, const char *p, std::size_t n) {
  return s.append(p, n);
}

const char *f5(const std::string &s) { return s.c_str(); }

std::string f7(const char *s, std::size_t n) { return std::string(s, n); }

std::string f8(std::istreambuf_iterator<char> first,
               std::istreambuf_iterator<char> last) {
  return std::string(first, last);
}

std::string f9(std::size_t n, char ch) { return std::string(n, ch); }

std::string f10(const char *s) { return std::string(s); }

const char *f11(const std::string &o) { return o.data(); }

std::string::iterator f12(std::string &s) { return s.begin(); }

void f13(std::string &s, std::size_t n) { return s.resize(n); }

std::string &f14(std::string &s, std::size_t pos, std::size_t count,
                 const char *p, std::size_t n) {
  return s.replace(pos, count, p, n);
}

std::string::iterator f15(std::string &s) { return s.end(); }

std::size_t f16(const std::string &s, const char *chars) {
  return s.find_last_of(chars);
}

std::string f17(std::string &&a0, const char *a1) { return std::move(a0) + a1; }

bool f18(const std::string &a, const char *b) { return a == b; }

std::size_t f19(const std::string &s) { return s.length(); }

std::string &f21(std::string &s, std::size_t n, char c) {
  return s.append(n, c);
}

bool f22(const std::string &s) { return s.empty(); }

std::string f23() { return std::string(); }

void f24(std::string &o) { return o.clear(); }

void f41(std::string &o, char c) { return o.push_back(c); }

void f25(std::string &o) { return o.shrink_to_fit(); }

char &f26(std::string &o, std::size_t idx) { return o.at(idx); }

std::string f27(const std::string &o) { return std::string(o); }

std::string f28(std::string &&o) { return std::string(std::move(o)); }

std::string &f29(std::string &dst, const std::string &src) { return dst = src; }

std::string &f30(std::string &dst, std::string &&src) {
  return dst = std::move(src);
}

std::size_t f32(const std::string &a0, const char *a1, std::size_t a2) {
  return a0.find(a1, a2);
}

std::string f33(int v) { return std::to_string(v); }

std::string f34(long v) { return std::to_string(v); }

std::string f35(long long v) { return std::to_string(v); }

std::string f36(unsigned v) { return std::to_string(v); }

std::string f37(unsigned long v) { return std::to_string(v); }

std::string f38(unsigned long long v) { return std::to_string(v); }

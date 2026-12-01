#include <algorithm>
#include <arpa/inet.h>
#include <array>
#include <cassert>
#include <cstddef>
#include <cstdint>
#include <errno.h>
#include <iterator>
#include <limits>
#include <map>
#include <memory>
#include <sys/select.h>
#include <sys/types.h>
#include <utility>
#include <vector>

static size_t add_sizes(size_t a, size_t b) { return a + b; }

static unsigned long take_ulong(unsigned long x) { return x; }

static ssize_t sub_signed(ssize_t a, ssize_t b) { return a - b; }

// Rules called with size_t, which is a typedef of an integer type that is
// translated to another Rust type. Containers of size_t are translated with
// the integer type.
static void size_t_in_rules() {
  // std::swap
  size_t s[2] = {1, 2};
  std::swap(s[0], s[1]);
  size_t a = 1, b = 2;
  std::swap(a, b);
  assert(s[0] == 2 && a == 2);

  // std::copy, converting the elements
  int src[3] = {1, 2, 3};
  size_t dst[3];
  std::copy(src, src + 3, dst);
  assert(dst[2] == 3);

  // std::array
  std::array<size_t, 3> ar = {1, 2, 3};
  std::array<size_t, 3> ar2 = ar;
  ar2 = ar;
  std::array<size_t, 3> ar3(std::move(ar2));
  ar3 = std::move(ar);
  assert(std::get<1>(ar3) == 2);

  // std::numeric_limits
  size_t mx = std::numeric_limits<size_t>::max();
  size_t mn = std::numeric_limits<size_t>::min();
  assert(mx > mn);

  // std::map
  std::map<size_t, size_t> m;
  m[1] = 2;
  size_t key = 3;
  m[std::move(key)] = 4;
  assert(m.find(1) != m.end());
  assert(m.begin()->first == 1);
  std::map<size_t, size_t> m2(std::move(m));
  assert(m2.size() == 2);

  // std::pair
  std::pair<size_t, size_t> p(1, 2);
  assert(std::get<0>(p) == 1);
  std::pair<size_t, size_t> p2(std::pair<int, int>(3, 4));
  std::pair<int, int> pi(5, 6);
  std::pair<size_t, size_t> p3(pi);
  p = pi;
  p = std::pair<int, int>(7, 8);
  assert(p.first == 7 && p2.second == 4 && p3.first == 5);

  // std::unique_ptr
  std::unique_ptr<size_t[]> ua = std::make_unique<size_t[]>(3);
  ua[1] = 4;
  assert(ua[1] == 4);
  std::unique_ptr<size_t> u;
  u.reset(new size_t(3));
  size_t *up = u.get();
  assert(*up == 3 && *u == 3);

  // std::vector
  std::vector<size_t> v(3);
  v.resize(5);
  v.erase(v.begin());
  std::vector<size_t> v2(src, src + 3);
  assert(v.size() == 4 && v2[1] == 2);

  // size_t variables with the elements of containers of size_t
  size_t k = 9;
  v.push_back(k);
  v.emplace_back(k);
  std::fill(v.begin(), v.end(), k);
  std::swap(v[0], k);
  size_t big = std::max(v[1], k);
  size_t &elem = v[2];
  elem = k;
  k = v.back();
  m2.emplace(k, k);
  assert(m2.find(k)->second == k);
  m2[k] = big;
  size_t &mv = m2[k];
  mv = 1;
  ar3[0] = k;
  k = ar3[1];
  std::pair<size_t, size_t> pk(k, k);
  pk.first = k;
  *u = k;
  ua[0] = k;
  std::vector<size_t> v3 = {k, k};
  v3.insert(v3.begin(), k);
  v3.resize(5, k);
  assert(std::find(v3.begin(), v3.end(), k) != v3.end());
  assert(v3.size() == 5 && big >= k && pk.second == k);

  // std::iterator conversion
  std::vector<size_t>::const_iterator ci = v.begin();
  assert(*ci == 9);
}

int main() {
  size_t n = sizeof(int) + 4;
  assert(n == sizeof(int) + 4);

  unsigned long ul = 10;
  size_t sz = 20;
  size_t mixed = sz + ul;
  assert(mixed == 30);

  assert(sz > ul);
  assert(ul < sz);
  assert(!(sz == ul));

  size_t chain = sz + ul + 5u + sizeof(long);
  assert(chain == 20 + 10 + 5 + sizeof(long));

  size_t acc = 100;
  acc += sizeof(double);
  acc *= 2;
  acc -= ul;
  assert(acc == (100 + sizeof(double)) * 2 - 10);

  sz = sz + 1;
  assert(sz == 21);

  size_t fr = add_sizes(sizeof(int) + sz, ul);
  assert(fr == sizeof(int) + 21 + 10);

  unsigned long fr2 = take_ulong(sz);
  assert(fr2 == 21);

  size_t lo = std::min(sz, sizeof(long) + ul);
  size_t hi = std::max(sizeof(int) + sz, ul);
  assert(lo == sizeof(long) + 10);
  assert(hi == sizeof(int) + 21);
  size_t bound = std::min(sz, (size_t)4);
  assert(bound == 4);

  int data[8];
  size_t count = sizeof(data) / sizeof(data[0]);
  for (size_t i = 0; i < count; i++) {
    data[i] = (int)(i * 2);
  }
  size_t total = 0;
  for (size_t i = 0; i < count; i++) {
    total += (size_t)data[i];
  }
  assert(total == 56);

  size_t cond = (sz > ul) ? sz + sizeof(int) : ul;
  assert(cond == 21 + sizeof(int));

  size_t arr[4] = {0, 1, 2, 3};
  size_t idx = (sizeof(int) > 2) ? 2 : 0;
  assert(arr[idx] == 2);

  ssize_t s1 = 5;
  ssize_t s2 = 12;
  ssize_t sd = sub_signed(s1, s2);
  assert(sd == -7);
  assert(sd < 0);

  long l = 3;
  ssize_t sm = s2 + l;
  assert(sm == 15);
  assert(sm > l);

  ssize_t smin = std::min(sd, sm);
  ssize_t smax = std::max(sd, sm);
  assert(smin == -7);
  assert(smax == 15);

  ssize_t delta = (ssize_t)sz - (ssize_t)ul;
  assert(delta == 11);

  typedef long long ll_t;
  ll_t a64 = 100;
  ssize_t b = 30;
  a64 -= b;
  assert(a64 == 70);
  a64 += b;
  assert(a64 == 100);
  ssize_t c = -20;
  a64 -= c;
  assert(a64 == 120);

  assert((int)(n % 7) == 1);

  const std::size_t mx = 5;
  std::size_t mins[] = {0, std::min<std::size_t>(1, mx), std::min(mx, mx - 3),
                        mx};
  assert(mins[1] == 1);
  assert(mins[2] == 2);

  std::pair<std::size_t, int> pr(sz, 1);
  assert(pr.first == 21);

  const size_t sizes[] = {1, 2, 3, 4};
  const size_t *sizes_end = std::end(sizes);
  assert(sizes_end - sizes == 4);
  assert(*(sizes_end - 1) == 4);

  fd_set set;
  FD_ZERO(&set);
  FD_SET(3, &set);
  assert(FD_ISSET(3, &set));

  errno = 42;
  assert(errno == 42);

  assert(ntohl(htonl(7)) == 7);
  size_t_in_rules();
  return 0;
}

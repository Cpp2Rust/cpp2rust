#include <assert.h>
#include <utility>
#include <vector>

int main() {
  std::pair<double, int> p1(1, 2);
  assert(p1.first == 1.0);
  assert(p1.second == 2);
  std::pair<double, int> p2{3, 4};
  assert(p2.first == 3.0);
  assert(p2.second == 4);
  std::pair<double, int> p3 = std::make_pair(5, 6);
  assert(p3.first == 5.0);
  assert(p3.second == 6);
  const int arr[2] = {1, 2};
  unsigned n = 2;
  std::vector<std::pair<const int *, size_t>> const_ptr_pairs(1);
  const_ptr_pairs[0] = std::make_pair(arr + 1, n);
  assert(*const_ptr_pairs[0].first == 2 && const_ptr_pairs[0].second == 2);

  std::pair<int, int> p{1, 2};
  std::pair<int, int> q{3, 4};
  int *f = &p.first;
  p = q;
  assert(*f == 3);
  std::pair<int, int> &alias = p;
  p = alias;
  assert(*f == 3);

  std::pair<int, int> a{1, 2};
  int *pa = &a.first;
  std::pair<int, int> b = std::move(a);
  *pa = 9;
  assert(b.first == 1);
  assert(a.first == 9);

  std::pair<int, int> d{1, 2};
  std::pair<int, int> s{3, 4};
  int *pd = &d.first;
  int *ps = &s.first;
  d = std::move(s);
  assert(*pd == 3);
  *ps = 5;
  assert(d.first == 3);
  assert(s.first == 5);

  std::pair<long, long> w{1, 2};
  std::pair<int, int> narrow{3, 4};
  long *pw = &w.first;
  w = narrow;
  assert(*pw == 3);
  std::pair<int, int> m{5, 6};
  w = std::move(m);
  assert(*pw == 5);

  (p = q).second = 7;
  assert(p.second == 7 && q.second == 4);
  (d = std::move(q)).first = 8;
  assert(d.first == 8 && d.second == 4);
  (w = narrow).second = 9;
  assert(w.first == 3 && w.second == 9);
  (w = std::move(narrow)).first = 10;
  assert(*pw == 10 && w.second == 4);

  std::vector<std::pair<int, int>> pairs{{1, 2}, {3, 4}};
  int *first = &pairs[0].first;
  pairs.erase(pairs.begin());
  assert(*first == 3 && pairs[0].second == 4);
  *first = 5;
  assert(pairs[0].first == 5);

  std::pair<int, int> left{1, 2};
  std::pair<int, int> right{3, 4};
  int *pl = &left.first;
  int *pr = &right.first;
  std::swap(left, right);
  assert(*pl == 3 && *pr == 1);
  assert(left.second == 4 && right.second == 2);
  return 0;
}

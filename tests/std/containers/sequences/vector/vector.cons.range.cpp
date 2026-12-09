#include <cassert>
#include <map>
#include <utility>
#include <vector>

int constructions = 0;
int moves = 0;

struct Foo {
  int v;

  Foo(int v) : v(v) { ++constructions; }

  Foo(const std::pair<const int, int> &kv) : v(kv.second) { ++constructions; }

  Foo(const Foo &other) : v(other.v) { ++constructions; }

  Foo(Foo &&other) : v(other.v) { ++moves; }

  Foo &operator=(const Foo &other) = default;

  Foo &operator=(Foo &&other) = default;
};

// N4950 [vector.cons]/10: vector(first, last) with random access iterators
// makes only N calls to the constructor of T and no reallocations.
namespace p10_random_access_iterators {
void test() {
  int src[] = {1, 2, 3, 4, 5};
  constructions = 0;
  moves = 0;
  std::vector<Foo> v(src, src + 5);
  assert(v.size() == 5 && v[0].v == 1 && v[4].v == 5);
  assert(constructions == 5);
  assert(moves == 0);
}
} // namespace p10_random_access_iterators

// N4950 [vector.cons]/10: vector(first, last) with bidirectional iterators,
// which are forward iterators, makes only N calls to the constructor of T and
// no reallocations.
namespace p10_bidirectional_iterators {
void test() {
  std::map<int, int> src;
  for (int k = 1; k <= 5; ++k) {
    src[k] = k * 10;
  }
  constructions = 0;
  moves = 0;
  std::vector<Foo> v(src.begin(), src.end());
  assert(v.size() == 5 && v[0].v == 10 && v[4].v == 50);
  assert(constructions == 5);
  assert(moves == 0);
}
} // namespace p10_bidirectional_iterators

int main() {
  p10_random_access_iterators::test();
  p10_bidirectional_iterators::test();
  return 0;
}

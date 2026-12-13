#include <cassert>
#include <cstddef>
#include <iterator>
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

  Foo(Foo &&other) noexcept : v(other.v) { ++moves; }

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

// N4950 [vector.cons]/10: vector(first, last) with input iterators makes order
// N calls to the copy constructor of T.
namespace p10_input_iterators {
struct Input {
  using iterator_category = std::input_iterator_tag;
  using value_type = int;
  using difference_type = std::ptrdiff_t;
  using pointer = int *;
  using reference = int &;

  int *p;

  int &operator*() const { return *p; }

  Input &operator++() {
    ++p;
    return *this;
  }

  Input operator++(int) {
    Input old = *this;
    ++p;
    return old;
  }

  bool operator==(const Input &other) const { return p == other.p; }

  bool operator!=(const Input &other) const { return p != other.p; }
};

void test() {
  int src[] = {1, 2, 3, 4, 5};
  constructions = 0;
  std::vector<Foo> v(Input{src}, Input{src + 5});
  assert(v.size() == 5 && v[0].v == 1 && v[4].v == 5);
  assert(constructions == 5);
}
} // namespace p10_input_iterators

// N4950 [vector.cons]/10, [expr.call]/7: vector(first, last) receives copies of
// non-trivial iterators: the caller's iterators are unchanged, and every copy
// the library makes is destroyed.
namespace p10_non_trivial_input_iterators {
int live = 0;

struct Input {
  using iterator_category = std::input_iterator_tag;
  using value_type = int;
  using difference_type = std::ptrdiff_t;
  using pointer = int *;
  using reference = int &;

  int *p;

  Input(int *p) : p(p) { ++live; }

  Input(const Input &other) : p(other.p) { ++live; }

  ~Input() { --live; }

  Input &operator=(const Input &other) = default;

  int &operator*() const { return *p; }

  Input &operator++() {
    ++p;
    return *this;
  }

  Input operator++(int) {
    Input old = *this;
    ++p;
    return old;
  }

  bool operator==(const Input &other) const { return p == other.p; }

  bool operator!=(const Input &other) const { return p != other.p; }
};

void test() {
  int src[] = {1, 2, 3};
  Input first(src);
  Input last(src + 3);
  std::vector<Foo> v(first, last);
  assert(v.size() == 3 && v[0].v == 1 && v[2].v == 3);
  assert(first.p == src && last.p == src + 3);
  assert(live == 2);
}
} // namespace p10_non_trivial_input_iterators

int main() {
  p10_random_access_iterators::test();
  p10_bidirectional_iterators::test();
  p10_input_iterators::test();
  p10_non_trivial_input_iterators::test();
  return 0;
}

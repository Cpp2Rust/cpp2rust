#include <cassert>
#include <cstddef>
#include <iterator>
#include <memory>
#include <utility>
#include <vector>

// N4950 [sequence.reqmts]/37-38: a.insert(p, i, j) requires T to be
// Cpp17EmplaceConstructible into X from *i, and inserts copies of the elements
// in [i, j) before p.
namespace p38_insert_range_by_conversion_function {
struct Ratio {
  int num;
  operator int() const { return num; }
};

void test() {
  Ratio ratios[] = {{1}, {2}};
  std::vector<long> longs;
  longs.insert(longs.end(), ratios, ratios + 2);
  assert(longs[0] == 1 && longs[1] == 2);
}
} // namespace p38_insert_range_by_conversion_function

namespace p38_insert_range_best_conversion_function {
struct Level {
  int raw;
  operator short() const { return static_cast<short>(raw); }
  operator long() const { return raw * 100L; }
};

void test() {
  Level levels[] = {{3}, {4}};
  std::vector<int> ints;
  ints.insert(ints.end(), levels, levels + 2);
  assert(ints[0] == 3 && ints[1] == 4);
}
} // namespace p38_insert_range_best_conversion_function

// N4950 [sequence.reqmts]/16-19: a = il assigns the range of il into a and
// returns *this.
namespace p18_assign_initializer_list {
void test() {
  std::vector<int> v = {1, 2, 3};
  assert((v = {4, 5}).size() == 2);
  assert(v[0] == 4 && v[1] == 5);
  v = {6, 7, 8, 9};
  assert(v.size() == 4 && v[0] == 6 && v[3] == 9);
}
} // namespace p18_assign_initializer_list

// N4950 [sequence.reqmts]/30: a.insert(p, rv) inserts a copy of rv (copy
// according to [container.alloc.reqmts]/2.3, where T is Cpp17MoveInsertable)
// before p.
namespace p30_insert_moves_pair {
void test() {
  std::pair<std::unique_ptr<int>, int> source(std::unique_ptr<int>(new int(1)),
                                              2);
  std::vector<std::pair<std::unique_ptr<int>, int>> pairs;
  pairs.insert(pairs.end(), std::move(source));
  assert(*pairs[0].first == 1);
  assert(source.first == nullptr);
  assert(source.second == 2);
}
} // namespace p30_insert_moves_pair

// N4950 [sequence.reqmts]/51-52: a.erase(q1, q2) erases the elements in
// [q1, q2) and returns an iterator to the element q2 pointed to.
namespace p52_erase_range {
void test() {
  std::vector<int> v = {1, 2, 3, 4, 5};
  std::vector<int>::iterator it = v.erase(v.begin() + 1, v.begin() + 3);
  assert(it == v.begin() + 1 && *it == 4);
  assert(v.size() == 3 && v[0] == 1 && v[1] == 4 && v[2] == 5);
  assert(v.erase(v.begin(), v.begin()) == v.begin() && v.size() == 3);
  it = v.erase(v.begin() + 1, v.end());
  assert(it == v.end() && v.size() == 1);
}
} // namespace p52_erase_range

// N4950 [sequence.reqmts]/60-63: a.assign(i, j) replaces the elements of a with
// a copy of [i, j).
namespace p63_assign_forward_iterators {
void test() {
  int src[] = {1, 2, 3, 4, 5};
  std::vector<int> v = {7, 8};
  v.assign(src, src + 5);
  assert(v.size() == 5 && v[0] == 1 && v[4] == 5);
  v.assign(src + 1, src + 3);
  assert(v.size() == 2 && v[0] == 2 && v[1] == 3);
  assert(v.capacity() >= 5);
  v.assign(src, src + 4);
  assert(v.size() == 4 && v[0] == 1 && v[3] == 4);
  std::vector<int> other = {9, 10, 11};
  v.assign(other.begin(), other.end());
  assert(v.size() == 3 && v[0] == 9 && v[2] == 11);
  v.assign(src, src);
  assert(v.empty());
}
} // namespace p63_assign_forward_iterators

namespace p63_assign_input_iterators {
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
  std::vector<int> v = {7, 8};
  v.assign(Input{src}, Input{src + 5});
  assert(v.size() == 5 && v[0] == 1 && v[4] == 5);
  v.assign(Input{src + 1}, Input{src + 3});
  assert(v.size() == 2 && v[0] == 2 && v[1] == 3);
  v.assign(Input{src}, Input{src});
  assert(v.empty());
}
} // namespace p63_assign_input_iterators

// N4950 [sequence.reqmts]/64: a.assign(il) is a.assign(il.begin(), il.end()).
namespace p64_assign_initializer_list {
void test() {
  std::vector<int> v = {1, 2, 3};
  v.assign({4, 5});
  assert(v.size() == 2 && v[0] == 4 && v[1] == 5);
  v.assign({6, 7, 8, 9});
  assert(v.size() == 4 && v[0] == 6 && v[3] == 9);
}
} // namespace p64_assign_initializer_list

// N4950 [sequence.reqmts]/65-67: a.assign(n, t) replaces the elements of a with
// n copies of t; T needs to be only Cpp17CopyInsertable and
// Cpp17CopyAssignable.
namespace p67_assign_fill {
struct Element {
  int value;
  Element(int value) : value(value) {}
  Element(const Element &other) : value(other.value) {}
  Element &operator=(const Element &other) {
    value = other.value;
    return *this;
  }
};

void test() {
  std::vector<Element> v;
  v.push_back(Element(1));
  v.push_back(Element(2));
  v.assign(3, Element(7));
  assert(v.size() == 3 && v[0].value == 7 && v[2].value == 7);
  v.assign(1, Element(8));
  assert(v.size() == 1 && v[0].value == 8);
  v.assign(5, Element(9));
  assert(v.size() == 5 && v[0].value == 9 && v[4].value == 9);
}
} // namespace p67_assign_fill

// N4950 [sequence.reqmts]/70-71: a.front() returns a const_reference to
// *a.begin() for a constant a.
namespace p71_front_const {
void test() {
  const std::vector<int> v = {4, 5};
  const int &first = v.front();
  assert(first == 4 && v.front() == v[0]);
}
} // namespace p71_front_const

// N4950 [sequence.reqmts]/104: a.push_back(rv) appends a copy of rv (copy
// according to [container.alloc.reqmts]/2.3, where T is Cpp17MoveInsertable).
namespace p104_push_back_moves_pair {
void test() {
  std::pair<std::unique_ptr<int>, int> source(std::unique_ptr<int>(new int(1)),
                                              2);
  std::vector<std::pair<std::unique_ptr<int>, int>> pairs;
  pairs.push_back(std::move(source));
  assert(*pairs[0].first == 1);
  assert(source.first == nullptr);
  assert(source.second == 2);
}
} // namespace p104_push_back_moves_pair

int main() {
  p38_insert_range_by_conversion_function::test();
  p38_insert_range_best_conversion_function::test();
  p18_assign_initializer_list::test();
  p30_insert_moves_pair::test();
  p52_erase_range::test();
  p63_assign_forward_iterators::test();
  p63_assign_input_iterators::test();
  p64_assign_initializer_list::test();
  p67_assign_fill::test();
  p71_front_const::test();
  p104_push_back_moves_pair::test();
  return 0;
}

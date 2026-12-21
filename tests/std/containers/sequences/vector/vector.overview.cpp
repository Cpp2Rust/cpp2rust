#include <cassert>
#include <cstddef>
#include <memory>
#include <vector>

// N4950 [vector.overview]/3: value_type is T.
namespace p3_value_type {
void test() {
  std::vector<int> v = {1, 2, 3};
  std::vector<int>::value_type x = v[1];
  assert(x == 2);
}
} // namespace p3_value_type

// N4950 [vector.overview]/3: allocator_type is Allocator.
namespace p3_allocator_type {
void test() {
  std::vector<int> v = {1, 2, 3};
  std::vector<int>::allocator_type a = v.get_allocator();
  int *p = a.allocate(1);
  *p = 4;
  assert(*p == 4);
  a.deallocate(p, 1);
}
} // namespace p3_allocator_type

// N4950 [vector.overview]/3: pointer is allocator_traits<Allocator>::pointer.
namespace p3_pointer {
void test() {
  std::vector<int> v = {1, 2, 3};
  std::vector<int>::pointer p = v.data();
  *p = 7;
  assert(v[0] == 7);
  ++p;
  assert(*p == 2);
}
} // namespace p3_pointer

// N4950 [vector.overview]/3: const_pointer is
// allocator_traits<Allocator>::const_pointer.
namespace p3_const_pointer {
void test() {
  const std::vector<int> v = {1, 2, 3};
  std::vector<int>::const_pointer p = v.data();
  assert(p[0] == 1 && p[2] == 3);
}
} // namespace p3_const_pointer

// N4950 [vector.overview]/3: reference is value_type&.
namespace p3_reference {
void test() {
  std::vector<int> v = {1, 2, 3};
  std::vector<int>::reference r = v[1];
  r = 8;
  assert(v[1] == 8);
  v[1] = 9;
  assert(r == 9);
}
} // namespace p3_reference

// N4950 [vector.overview]/3: const_reference is const value_type&.
namespace p3_const_reference {
void test() {
  std::vector<int> v = {1, 2, 3};
  std::vector<int>::const_reference r = v[2];
  assert(r == 3);
  v[2] = 6;
  assert(r == 6);
}
} // namespace p3_const_reference

// N4950 [vector.overview]/3: size_type is an unsigned integer type.
namespace p3_size_type {
void test() {
  std::vector<int> v = {1, 2, 3};
  std::vector<int>::size_type n = v.size();
  assert(n == 3);
  n = 0;
  --n;
  assert(n > v.size());
}
} // namespace p3_size_type

// N4950 [vector.overview]/3: difference_type is a signed integer type.
namespace p3_difference_type {
void test() {
  std::vector<int> v = {1, 2, 3};
  std::vector<int>::difference_type d = v.end() - v.begin();
  assert(d == 3);
  d = v.begin() - v.end();
  assert(d == -3);
}
} // namespace p3_difference_type

// N4950 [vector.overview]/3: iterator is the type of begin() and end().
namespace p3_iterator {
void test() {
  std::vector<int> v = {1, 2, 3};
  std::vector<int>::iterator it = v.begin();
  *it = 5;
  assert(v[0] == 5);
  ++it;
  assert(*it == 2);
  it += 2;
  assert(it == v.end());
}
} // namespace p3_iterator

// N4950 [vector.overview]/3: const_iterator is the type of cbegin() and
// cend().
namespace p3_const_iterator {
void test() {
  std::vector<int> v = {1, 2, 3};
  std::vector<int>::const_iterator it = v.cbegin();
  assert(*it == 1);
  ++it;
  assert(*it == 2);
  it += 2;
  assert(it == v.cend());
}
} // namespace p3_const_iterator

int main() {
  p3_value_type::test();
  p3_allocator_type::test();
  p3_pointer::test();
  p3_const_pointer::test();
  p3_reference::test();
  p3_const_reference::test();
  p3_size_type::test();
  p3_difference_type::test();
  p3_iterator::test();
  p3_const_iterator::test();
  return 0;
}

#include <cassert>
#include <cstddef>
#include <vector>

int allocations[8];

template <class T> struct Alloc {
  using value_type = T;

  int id;

  Alloc(int id) : id(id) {}

  T *allocate(std::size_t n) {
    ++allocations[id];
    return new T[n];
  }

  void deallocate(T *p, std::size_t) { delete[] p; }
};

template <class T> bool operator==(const Alloc<T> &a, const Alloc<T> &b) {
  return a.id == b.id;
}

// N4950 [vector.cons]/1: vector(const Allocator&) constructs an empty vector,
// using the specified allocator.
namespace p1_allocator {
void test() {
  std::vector<int, Alloc<int>> v(Alloc<int>(1));
  assert(v.empty());
  assert(allocations[1] == 0);
  v.push_back(1);
  assert(v[0] == 1);
  assert(allocations[1] == 1);
}
} // namespace p1_allocator

// N4950 [vector.cons]/4: vector(n, const Allocator&) constructs a vector with n
// default-inserted elements using the specified allocator.
namespace p4_count_allocator {
void test() {
  std::vector<int, Alloc<int>> v(3, Alloc<int>(2));
  assert(v.size() == 3);
  assert(v[0] == 0 && v[1] == 0 && v[2] == 0);
  assert(allocations[2] == 1);
}
} // namespace p4_count_allocator

// N4950 [vector.cons]/7: vector(n, value, const Allocator&) constructs a vector
// with n copies of value, using the specified allocator.
namespace p7_count_value_allocator {
void test() {
  std::vector<int, Alloc<int>> v(3, 5, Alloc<int>(3));
  assert(v.size() == 3);
  assert(v[0] == 5 && v[1] == 5 && v[2] == 5);
  assert(allocations[3] == 1);
}
} // namespace p7_count_value_allocator

// N4950 [vector.cons]/9: vector(first, last, const Allocator&) constructs a
// vector equal to the range [first, last), using the specified allocator.
namespace p9_range_allocator {
void test() {
  int src[] = {1, 2, 3};
  std::vector<int, Alloc<int>> v(src, src + 3, Alloc<int>(4));
  assert(v.size() == 3);
  assert(v[0] == 1 && v[1] == 2 && v[2] == 3);
  assert(allocations[4] != 0);
}
} // namespace p9_range_allocator

// N4950 [vector.overview]: vector(initializer_list<T>, const Allocator&)
// constructs a vector with the elements of the list, using the specified
// allocator.
namespace initializer_list_allocator {
void test() {
  std::vector<int, Alloc<int>> v({1, 2}, Alloc<int>(5));
  assert(v.size() == 2);
  assert(v[0] == 1 && v[1] == 2);
  assert(allocations[5] == 1);
}
} // namespace initializer_list_allocator

int main() {
  p1_allocator::test();
  p4_count_allocator::test();
  p7_count_value_allocator::test();
  p9_range_allocator::test();
  initializer_list_allocator::test();
  return 0;
}

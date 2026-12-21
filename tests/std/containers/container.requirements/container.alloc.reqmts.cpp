// no-compile: refcount, unsafe
// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <cstddef>
#include <type_traits>
#include <utility>
#include <vector>

int allocations[16];
int deallocations[16];
int next_id = 0;

template <class T> struct Alloc {
  using value_type = T;

  int id;

  Alloc() : id(next_id) {}

  Alloc(int id) : id(id) {}

  T *allocate(std::size_t n) {
    ++allocations[id];
    return new T[n];
  }

  void deallocate(T *p, std::size_t n) {
    ++deallocations[id];
    delete[] p;
  }
};

template <class T> bool operator==(const Alloc<T> &a, const Alloc<T> &b) {
  return a.id == b.id;
}

// N4950 [container.alloc.reqmts]/13-14: X u(t, m) copies the elements of t
// using the allocator m.
namespace p14_copy_with_allocator {
void test() {
  next_id = 5;
  std::vector<int, Alloc<int>> t;
  t.push_back(1);
  std::vector<int, Alloc<int>> u(t, Alloc<int>(6));
  assert(u.size() == 1 && u[0] == 1);
  assert(allocations[5] == 1);
  assert(allocations[6] == 1);
}
} // namespace p14_copy_with_allocator

// N4950 [container.alloc.reqmts]/18-20: X u(rv, m) takes the storage of rv in
// constant time if m == rv.get_allocator().
namespace p20_move_with_equal_allocator {
void test() {
  next_id = 7;
  std::vector<int, Alloc<int>> rv;
  rv.push_back(1);
  int *p = rv.data();
  std::vector<int, Alloc<int>> u(std::move(rv), Alloc<int>(7));
  assert(u.data() == p);
  assert(u[0] == 1);
  assert(allocations[7] == 1);
}
} // namespace p20_move_with_equal_allocator

// N4950 [container.alloc.reqmts]/18-20: X u(rv, m) move constructs the
// elements of rv into storage from m if m != rv.get_allocator().
namespace p20_move_with_unequal_allocator {
void test() {
  next_id = 8;
  std::vector<int, Alloc<int>> rv;
  rv.push_back(1);
  rv.push_back(2);
  int *p = rv.data();
  std::vector<int, Alloc<int>> u(std::move(rv), Alloc<int>(9));
  assert(u.data() != p);
  assert(u.size() == 2 && u[0] == 1 && u[1] == 2);
  assert(allocations[8] == 2);
  assert(allocations[9] == 1);
}
} // namespace p20_move_with_unequal_allocator

// N4950 [container.alloc.reqmts]/26-27: a = rv with
// propagate_on_container_move_assignment false move assigns or destroys the
// elements of a when the allocators are unequal, so a keeps its storage
// allocator.
namespace p27_move_assignment_unequal_allocators {
void test() {
  next_id = 1;
  std::vector<int, Alloc<int>> a;
  a.push_back(1);
  next_id = 2;
  std::vector<int, Alloc<int>> b;
  b.push_back(2);
  b.push_back(3);
  int *p = b.data();
  a = std::move(b);
  assert(a.data() != p);
  assert(a.size() == 2);
  assert(a[0] == 2 && a[1] == 3);
  assert(allocations[1] == 2);
  assert(deallocations[1] == 1);
  assert(allocations[2] == 2);
  assert(deallocations[2] == 1);
}
} // namespace p27_move_assignment_unequal_allocators

// N4950 [container.alloc.reqmts]/27: a = rv takes the storage of rv when the
// allocators are equal.
namespace p27_move_assignment_equal_allocators {
void test() {
  next_id = 3;
  std::vector<int, Alloc<int>> a;
  a.push_back(1);
  std::vector<int, Alloc<int>> b;
  b.push_back(2);
  int *p = b.data();
  a = std::move(b);
  assert(a.data() == p);
  assert(a[0] == 2);
  assert(allocations[3] == 2);
  assert(deallocations[3] == 1);
}
} // namespace p27_move_assignment_equal_allocators

// N4950 [allocator.requirements.general]/90: X::is_always_equal true means that
// any two allocators of X compare equal, so a = rv takes the storage of rv.
namespace p90_move_assignment_always_equal {
int always_equal_allocations = 0;

template <class T> struct AlwaysEqualAlloc {
  using value_type = T;
  using is_always_equal = std::true_type;

  int id = 0;

  T *allocate(std::size_t n) {
    ++always_equal_allocations;
    return new T[n];
  }

  void deallocate(T *p, std::size_t n) { delete[] p; }
};

template <class T>
bool operator==(const AlwaysEqualAlloc<T> &, const AlwaysEqualAlloc<T> &) {
  return true;
}

void test() {
  std::vector<int, AlwaysEqualAlloc<int>> a;
  a.push_back(1);
  std::vector<int, AlwaysEqualAlloc<int>> b;
  b.push_back(2);
  int *p = b.data();
  a = std::move(b);
  assert(a.data() == p);
  assert(a[0] == 2);
  assert(always_equal_allocations == 2);
}
} // namespace p90_move_assignment_always_equal

// N4950 [allocator.requirements.general]/91: X::is_always_equal defaults to
// is_empty<X>::type, so a = rv takes the storage of rv for an empty allocator.
namespace p91_move_assignment_empty_allocator {
int empty_allocations = 0;

template <class T> struct EmptyAlloc {
  using value_type = T;

  T *allocate(std::size_t n) {
    ++empty_allocations;
    return new T[n];
  }

  void deallocate(T *p, std::size_t n) { delete[] p; }
};

template <class T>
bool operator==(const EmptyAlloc<T> &, const EmptyAlloc<T> &) {
  return true;
}

void test() {
  std::vector<int, EmptyAlloc<int>> a;
  a.push_back(1);
  std::vector<int, EmptyAlloc<int>> b;
  b.push_back(2);
  int *p = b.data();
  a = std::move(b);
  assert(a.data() == p);
  assert(a[0] == 2);
  assert(empty_allocations == 2);
}
} // namespace p91_move_assignment_empty_allocator

// N4950 [container.alloc.reqmts]/6, /11: X u(m) has u.get_allocator() == m.
namespace p11_get_allocator {
void test() {
  std::vector<int, Alloc<int>> u(Alloc<int>(7));
  assert(u.get_allocator().id == 7);
  assert(u.get_allocator() == Alloc<int>(7));
}
} // namespace p11_get_allocator

int main() {
  p14_copy_with_allocator::test();
  p20_move_with_equal_allocator::test();
  p20_move_with_unequal_allocator::test();
  p27_move_assignment_unequal_allocators::test();
  p27_move_assignment_equal_allocators::test();
  p90_move_assignment_always_equal::test();
  p91_move_assignment_empty_allocator::test();
  p11_get_allocator::test();
  return 0;
}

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

template <class T, class Pocca, class Pocma, class Pocs> struct Alloc {
  using value_type = T;
  using propagate_on_container_copy_assignment = Pocca;
  using propagate_on_container_move_assignment = Pocma;
  using propagate_on_container_swap = Pocs;

  int id;

  Alloc() : id(next_id) {}

  T *allocate(std::size_t n) {
    ++allocations[id];
    return new T[n];
  }

  void deallocate(T *p, std::size_t n) {
    ++deallocations[id];
    delete[] p;
  }
};

template <class T, class Pocca, class Pocma, class Pocs>
bool operator==(const Alloc<T, Pocca, Pocma, Pocs> &a,
                const Alloc<T, Pocca, Pocma, Pocs> &b) {
  return a.id == b.id;
}

// N4950 [container.reqmts]/64: containers obtain memory using an allocator.
namespace p64_memory_from_allocator {
void test() {
  next_id = 1;
  {
    std::vector<int,
                Alloc<int, std::false_type, std::false_type, std::false_type>>
        v;
    v.reserve(4);
    v.push_back(1);
    v.push_back(2);
    v.push_back(3);
    assert(allocations[1] == 1);
    assert(deallocations[1] == 0);
  }
  assert(deallocations[1] == 1);
}
} // namespace p64_memory_from_allocator

// N4950 [container.reqmts]/64: copy constructors obtain an allocator by
// calling select_on_container_copy_construction on the allocator of the
// container being copied, which returns a copy of it by default.
namespace p64_copy_constructor_allocator {
void test() {
  next_id = 2;
  std::vector<int,
              Alloc<int, std::false_type, std::false_type, std::false_type>>
      v;
  v.push_back(1);
  next_id = 3;
  std::vector<int,
              Alloc<int, std::false_type, std::false_type, std::false_type>>
      w(v);
  assert(w[0] == 1);
  assert(allocations[2] == 2);
  assert(allocations[3] == 0);
}
} // namespace p64_copy_constructor_allocator

// N4950 [container.reqmts]/64: move constructors obtain an allocator by move
// construction from the allocator of the container being moved.
namespace p64_move_constructor_allocator {
void test() {
  next_id = 4;
  std::vector<int,
              Alloc<int, std::false_type, std::false_type, std::false_type>>
      v;
  v.push_back(1);
  next_id = 5;
  std::vector<int,
              Alloc<int, std::false_type, std::false_type, std::false_type>>
      w(std::move(v));
  assert(allocations[4] == 1);
  w.push_back(2);
  assert(w[0] == 1 && w[1] == 2);
  assert(allocations[4] == 2);
  assert(allocations[5] == 0);
}
} // namespace p64_move_constructor_allocator

// N4950 [container.reqmts]/64.1: copy assignment replaces the allocator if
// propagate_on_container_copy_assignment is true.
namespace p64_copy_assignment_propagates {
void test() {
  next_id = 6;
  std::vector<int, Alloc<int, std::true_type, std::false_type, std::false_type>>
      a;
  a.push_back(1);
  next_id = 7;
  std::vector<int, Alloc<int, std::true_type, std::false_type, std::false_type>>
      b;
  b.push_back(2);
  b.push_back(3);
  a = b;
  assert(a[0] == 2 && a[1] == 3);
  assert(deallocations[6] == 1);
  assert(allocations[6] == 1);
  assert(allocations[7] == 3);
}
} // namespace p64_copy_assignment_propagates

// N4950 [container.reqmts]/64: copy assignment keeps the allocator if
// propagate_on_container_copy_assignment is false.
namespace p64_copy_assignment_keeps_allocator {
void test() {
  next_id = 8;
  std::vector<int,
              Alloc<int, std::false_type, std::false_type, std::false_type>>
      a;
  a.push_back(1);
  next_id = 9;
  std::vector<int,
              Alloc<int, std::false_type, std::false_type, std::false_type>>
      b;
  b.push_back(2);
  b.push_back(3);
  a = b;
  assert(a[0] == 2 && a[1] == 3);
  assert(allocations[8] == 2);
  assert(deallocations[8] == 1);
  assert(allocations[9] == 2);
}
} // namespace p64_copy_assignment_keeps_allocator

// N4950 [container.reqmts]/64.2: move assignment replaces the allocator if
// propagate_on_container_move_assignment is true, and the target takes the
// storage of the source.
namespace p64_move_assignment_propagates {
void test() {
  next_id = 10;
  std::vector<int, Alloc<int, std::false_type, std::true_type, std::false_type>>
      a;
  a.push_back(1);
  next_id = 11;
  std::vector<int, Alloc<int, std::false_type, std::true_type, std::false_type>>
      b;
  b.push_back(2);
  int *p = b.data();
  a = std::move(b);
  assert(a.data() == p);
  assert(a[0] == 2);
  assert(deallocations[10] == 1);
  a.push_back(3);
  assert(a[0] == 2 && a[1] == 3);
  assert(allocations[10] == 1);
  assert(allocations[11] == 2);
}
} // namespace p64_move_assignment_propagates

// N4950 [container.reqmts]/33-34: b.cbegin() returns
// const_cast<X const&>(b).begin().
namespace p34_cbegin {
void test() {
  std::vector<int> v = {1, 2};
  assert(*v.cbegin() == 1);
  assert(v.cbegin() + 2 == v.cend());
  std::vector<int> empty;
  assert(empty.cbegin() == empty.cend());
}
} // namespace p34_cbegin

// N4950 [container.reqmts]/56-57: c.max_size() returns the size of the largest
// possible container.
namespace p57_max_size {
void test() {
  std::vector<int> v = {1, 2};
  assert(v.max_size() >= v.size());
  assert(v.max_size() == std::vector<int>().max_size());
}
} // namespace p57_max_size

int main() {
  p64_memory_from_allocator::test();
  p64_copy_constructor_allocator::test();
  p64_move_constructor_allocator::test();
  p64_copy_assignment_propagates::test();
  p64_copy_assignment_keeps_allocator::test();
  p64_move_assignment_propagates::test();
  p34_cbegin::test();
  p57_max_size::test();
  return 0;
}

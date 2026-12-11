// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <cstddef>
#include <limits>
#include <memory>

// N4950 [allocator.traits.members]/8: max_size(a) is a.max_size() if that
// expression is well-formed; otherwise, numeric_limits<size_type>::max() /
// sizeof(value_type).
namespace p8_max_size_default {
template <class T> struct Alloc {
  using value_type = T;

  Alloc() = default;

  T *allocate(std::size_t n) { return std::allocator<T>().allocate(n); }

  void deallocate(T *p, std::size_t n) { std::allocator<T>().deallocate(p, n); }
};

void test() {
  Alloc<int> a;
  std::allocator_traits<Alloc<int>>::size_type n =
      std::allocator_traits<Alloc<int>>::max_size(a);
  assert(n == std::numeric_limits<std::size_t>::max() / sizeof(int));
}
} // namespace p8_max_size_default

// N4950 [allocator.traits.members]/9:
// select_on_container_copy_construction(rhs) is
// rhs.select_on_container_copy_construction() if that expression is
// well-formed; otherwise, rhs.
namespace p9_select_on_container_copy_construction_default {
template <class T> struct Alloc {
  using value_type = T;

  int id = 0;

  Alloc() = default;

  explicit Alloc(int id) : id(id) {}

  T *allocate(std::size_t n) { return std::allocator<T>().allocate(n); }

  void deallocate(T *p, std::size_t n) { std::allocator<T>().deallocate(p, n); }
};

void test() {
  Alloc<int> a(7);
  Alloc<int> b =
      std::allocator_traits<Alloc<int>>::select_on_container_copy_construction(
          a);
  assert(b.id == 7);
}
} // namespace p9_select_on_container_copy_construction_default

int main() {
  p8_max_size_default::test();
  p9_select_on_container_copy_construction_default::test();
  return 0;
}

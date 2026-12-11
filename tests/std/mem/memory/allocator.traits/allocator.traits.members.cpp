// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <cstddef>
#include <cstdint>
#include <memory>

// N4950 [allocator.traits.members]/8: max_size(a) is a.max_size() if that
// expression is well-formed; otherwise, numeric_limits<size_type>::max() /
// sizeof(value_type).
namespace p8_max_size_default {
struct Alloc {
  using value_type = int;

  Alloc() = default;

  int *allocate(std::size_t n) { return std::allocator<int>().allocate(n); }

  void deallocate(int *p, std::size_t n) {
    std::allocator<int>().deallocate(p, n);
  }
};

void test() {
  Alloc a;
  std::allocator_traits<Alloc>::size_type n =
      std::allocator_traits<Alloc>::max_size(a);
  assert(n == SIZE_MAX / sizeof(int));
}
} // namespace p8_max_size_default

// N4950 [allocator.traits.members]/9: select_on_container_copy_construction(rhs)
// is rhs.select_on_container_copy_construction() if that expression is
// well-formed; otherwise, rhs.
namespace p9_select_on_container_copy_construction_default {
struct Alloc {
  using value_type = int;

  int id = 0;

  Alloc() = default;

  explicit Alloc(int id) : id(id) {}

  int *allocate(std::size_t n) { return std::allocator<int>().allocate(n); }

  void deallocate(int *p, std::size_t n) {
    std::allocator<int>().deallocate(p, n);
  }
};

void test() {
  Alloc a(7);
  Alloc b =
      std::allocator_traits<Alloc>::select_on_container_copy_construction(
          a);
  assert(b.id == 7);
}
} // namespace p9_select_on_container_copy_construction_default

int main() {
  p8_max_size_default::test();
  p9_select_on_container_copy_construction_default::test();
  return 0;
}

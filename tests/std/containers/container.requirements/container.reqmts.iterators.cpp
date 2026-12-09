#include <cassert>
#include <utility>
#include <vector>

// N4950 [container.reqmts]/67: passing a container as an argument to a library
// function does not invalidate iterators to the objects within it, so an
// iterator into rv refers to the same element in u after X u(rv).
namespace p67_move_constructor_keeps_iterators {
void test() {
  std::vector<int> src{1, 2, 3};
  auto it = src.begin();
  std::vector<int> dst(std::move(src));
  assert(&*it == &dst[0]);
  assert(*it == 1);
}
} // namespace p67_move_constructor_keeps_iterators

// N4950 [container.reqmts]/67: an iterator into rv refers to the same element
// in a after a = rv, when the storage of rv is taken.
namespace p67_move_assignment_keeps_iterators {
void test() {
  std::vector<int> src{1, 2, 3};
  std::vector<int> dst;
  auto it = src.begin();
  dst = std::move(src);
  assert(&*it == &dst[0]);
  ++it;
  assert(*it == 2);
}
} // namespace p67_move_assignment_keeps_iterators

// N4950 [container.reqmts]/65, /66.6: every iterator referring to an element in
// one container before the swap refers to the same element in the other
// container after the swap.
namespace p66_swap_keeps_iterators {
void test() {
  std::vector<int> a{1, 2};
  std::vector<int> b{3};
  auto it_a = a.begin();
  auto it_b = b.begin();
  a.swap(b);
  assert(&*it_a == &b[0]);
  assert(&*it_b == &a[0]);
  *it_a = 10;
  assert(b[0] == 10);
}
} // namespace p66_swap_keeps_iterators

int main() {
  p67_move_constructor_keeps_iterators::test();
  p67_move_assignment_keeps_iterators::test();
  p66_swap_keeps_iterators::test();
  return 0;
}

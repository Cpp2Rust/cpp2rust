// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <initializer_list>
#include <utility>
#include <vector>

// N4950 [class.copy.ctor]/11: a copy/move constructor that is not
// user-provided is trivial.
namespace p11_defaulted_move_constructor_is_trivial {
struct MoveOnly {
  int value;
  MoveOnly(int value) : value(value) {}
  MoveOnly(const MoveOnly &) = delete;
  MoveOnly(MoveOnly &&) = default;
};

MoveOnly pass(MoveOnly object) { return object; }

void test() {
  MoveOnly result = pass(MoveOnly(7));
  assert(result.value == 7);
}
} // namespace p11_defaulted_move_constructor_is_trivial

// N4950 [class.copy.ctor]/14: the implicitly-defined move constructor
// performs a memberwise move, so a trivial move leaves the source unchanged.
namespace p14_trivial_move_keeps_source {
int read_by_value(std::vector<int>::iterator it) { return *it; }

void test() {
  std::initializer_list<int> source = {1, 2, 3};
  std::initializer_list<int> moved = std::move(source);
  assert(moved.size() == 3);
  assert(source.size() == 3);
  std::vector<int> values{7, 8};
  std::vector<int>::iterator it = values.begin();
  assert(read_by_value(std::move(it)) == 7);
  assert(*it == 7);
  std::vector<int>::iterator moved_it = std::move(it);
  assert(*moved_it == 7);
  assert(*it == 7);
}
} // namespace p14_trivial_move_keeps_source

// N4950 [class.copy.ctor]/14: the implicitly-defined copy constructor
// direct-initializes each element of an array member with the corresponding
// element of the source.
namespace p14_array_member_copied_elementwise {
int copies = 0;

struct S {
  int value;
  S(int v) : value(v) {}
  S(const S &other) : value(other.value + 100) { ++copies; }
};

struct WithArray {
  S items[2];
};

struct WithGrid {
  S grid[2][2];
};

WithArray pass_through(WithArray holder) { return holder; }

void test() {
  WithArray source{{S(1), S(2)}};
  WithArray copy = source;
  assert(copy.items[0].value == 101);
  assert(copy.items[1].value == 102);
  assert(source.items[0].value == 1);

  WithGrid grid_source{{{S(3), S(4)}, {S(5), S(6)}}};
  WithGrid grid_copy(grid_source);
  assert(grid_copy.grid[0][1].value == 104);
  assert(grid_copy.grid[1][0].value == 105);

  assert(WithArray(source).items[1].value == 102);

  assert(copies == 8);
}
} // namespace p14_array_member_copied_elementwise

int main() {
  p11_defaulted_move_constructor_is_trivial::test();
  p14_trivial_move_keeps_source::test();
  p14_array_member_copied_elementwise::test();
  return 0;
}

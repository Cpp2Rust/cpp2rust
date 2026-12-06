// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <algorithm>
#include <cassert>
#include <concepts>
#include <vector>

// N4950 [concept.equalitycomparable]/1.3: t != u is the opposite of t == u,
// also when the type defines both operators.
namespace p1_3_not_equal {
static int not_equal_calls = 0;

struct Meters {
  int value;
  bool operator==(const Meters &other) const { return value == other.value; }
  bool operator!=(const Meters &other) const {
    ++not_equal_calls;
    return value != other.value;
  }
};

void test() {
  Meters three{3};
  Meters also_three{3};
  Meters four{4};
  assert(three == also_three);
  assert(!(three != also_three));
  assert(three != four);
  assert(not_equal_calls == 2);
}
} // namespace p1_3_not_equal

// N4950 [concept.equalitycomparable]/1.2, /1.4: u == t and u != t give the
// results of t == u and t != u.
namespace p1_2_reversed_operands {
struct Meters {
  int value;
  bool operator==(const int &other) const { return value == other; }
};

void test() {
  Meters three{3};
  assert(three == 3);
  assert(3 == three);
  assert(three != 4);
  assert(4 != three);
}
} // namespace p1_2_reversed_operands

// N4950 [concept.equalitycomparable]/1: the operands may have different
// types.
namespace p1_different_types {
struct Meters {
  int value;
  bool operator==(const int &other) const { return value == other; }
};

void test() {
  std::vector<Meters> lengths{{1}, {2}, {3}};
  auto found = std::find(lengths.begin(), lengths.end(), 2);
  assert(found != lengths.end());
  assert(found->value == 2);
  assert(std::find(lengths.begin(), lengths.end(), 7) == lengths.end());
}
} // namespace p1_different_types

// N4950 [concept.equalitycomparable]/1, [over.match.oper]/3.4: a != b is
// rewritten from a == b, but a == b is never rewritten from a != b, so a type
// with only operator!= does not model equality_comparable.
namespace p1_not_equal_only {
struct Code {
  int value;
  bool operator!=(const Code &other) const { return value != other.value; }
};

static_assert(!std::equality_comparable<Code>);

void test() {
  Code a{1};
  Code b{2};
  assert(a != b);
  assert(!(a != a));
}
} // namespace p1_not_equal_only

int main() {
  p1_3_not_equal::test();
  p1_2_reversed_operands::test();
  p1_different_types::test();
  p1_not_equal_only::test();
  return 0;
}

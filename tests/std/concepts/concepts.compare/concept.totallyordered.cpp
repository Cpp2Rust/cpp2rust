// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <compare>
#include <concepts>

// N4950 [concept.totallyordered]/1: t < u, t > u, t <= u and t >= u are each
// their own expression, and a type may define each of them.
namespace p1_each_relation_is_an_operator {
static int greater_calls = 0;
static int less_equal_calls = 0;
static int greater_equal_calls = 0;

struct Score {
  int points;
  bool operator==(const Score &other) const { return points == other.points; }
  bool operator<(const Score &other) const { return points < other.points; }
  bool operator>(const Score &other) const {
    ++greater_calls;
    return points > other.points;
  }
  bool operator<=(const Score &other) const {
    ++less_equal_calls;
    return points <= other.points;
  }
  bool operator>=(const Score &other) const {
    ++greater_equal_calls;
    return points >= other.points;
  }
};

void test() {
  Score low{10};
  Score high{20};
  assert(low < high);
  assert(high > low);
  assert(low <= high);
  assert(low <= low);
  assert(high >= low);
  assert(!(low >= high));
  assert(greater_calls == 1);
  assert(less_equal_calls == 2);
  assert(greater_equal_calls == 2);
}
} // namespace p1_each_relation_is_an_operator

// N4950 [concept.totallyordered]/1, [over.match.oper]/3.4: a type with only
// operator<=> has the four relations, each rewritten to a comparison of the
// result of <=> with zero.
namespace p1_relations_from_three_way {
struct Level {
  int depth;
  bool operator==(const Level &other) const { return depth == other.depth; }
  std::strong_ordering operator<=>(const Level &other) const {
    return depth <=> other.depth;
  }
};

void test() {
  Level shallow{1};
  Level deep{5};
  assert(shallow < deep);
  assert(deep > shallow);
  assert(shallow <= deep);
  assert(shallow <= shallow);
  assert(deep >= shallow);
  assert(!(shallow >= deep));
}
} // namespace p1_relations_from_three_way

// N4950 [concept.totallyordered]/1: an operator that the type defines is used
// for its relation, and <=> for the others.
namespace p1_operator_preferred_over_three_way {
static int greater_calls = 0;

struct Level {
  int depth;
  std::strong_ordering operator<=>(const Level &other) const {
    return depth <=> other.depth;
  }
  bool operator>(const Level &other) const {
    ++greater_calls;
    return depth > other.depth;
  }
};

void test() {
  Level shallow{1};
  Level deep{5};
  assert(deep > shallow);
  assert(greater_calls == 1);
  assert(shallow < deep);
  assert(deep >= shallow);
  assert(greater_calls == 1);
}
} // namespace p1_operator_preferred_over_three_way

// N4950 [concept.totallyordered]/1: a type with only some of the four
// relations does not model totally_ordered, but each relation it has is still
// an expression of its own.
namespace p1_some_relations {
struct Deadline {
  int day;
  bool operator>(const Deadline &other) const { return day > other.day; }
  bool operator<=(const Deadline &other) const { return day <= other.day; }
};

static_assert(!std::totally_ordered<Deadline>);

void test() {
  Deadline early{3};
  Deadline late{9};
  assert(late > early);
  assert(!(early > late));
  assert(early <= late);
  assert(early <= early);
}
} // namespace p1_some_relations

// N4950 [concept.totallyordered]/1, [over.match.oper]/3.4: a relation with a
// second operand of another type is used in the direction it is declared, and
// without the reverse direction the types do not model totally_ordered_with.
namespace p1_one_direction_with_other_type {
struct Temperature {
  int degrees;
  bool operator<(const int &other) const { return degrees < other; }
  bool operator>=(const int &other) const { return degrees >= other; }
};

static_assert(!std::totally_ordered_with<Temperature, int>);

void test() {
  Temperature cold{-5};
  assert(cold < 0);
  assert(!(cold < -10));
  assert(cold >= -5);
  assert(!(cold >= 0));
}
} // namespace p1_one_direction_with_other_type

int main() {
  p1_each_relation_is_an_operator::test();
  p1_relations_from_three_way::test();
  p1_operator_preferred_over_three_way::test();
  p1_some_relations::test();
  p1_one_direction_with_other_type::test();
  return 0;
}

// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <algorithm>
#include <cassert>
#include <compare>

// N4950 [class.spaceship]/1: a defaulted operator<=> compares the members in
// declaration order, and the first that differs decides.
namespace p1_memberwise_in_declaration_order {
struct Date {
  int year;
  int month;
  int day;
  std::strong_ordering operator<=>(const Date &) const = default;
};

void test() {
  Date earlier{2020, 5, 17};
  Date later_day{2020, 5, 18};
  Date later_year{2021, 1, 1};
  assert((earlier <=> later_day) < 0);
  assert((later_year <=> later_day) > 0);
  assert((earlier <=> earlier) == 0);
  assert(earlier < later_day);
  assert(later_year > earlier);
  assert(earlier <= earlier);
  assert(later_year >= later_day);
  assert(earlier == earlier);
  assert(earlier != later_day);
}
} // namespace p1_memberwise_in_declaration_order

// N4950 [class.spaceship]/2: with a return type of auto, the result type is
// the common comparison category of the members, here partial_ordering.
namespace p2_common_comparison_category {
struct Reading {
  int sensor;
  double value;
  auto operator<=>(const Reading &) const = default;
};

void test() {
  Reading low{1, 0.5};
  Reading high{1, 2.5};
  std::partial_ordering order = low <=> high;
  assert(order < 0);
  assert(low < high);
  assert(high > low);
  assert(low <= low);
  assert(high >= low);
}
} // namespace p2_common_comparison_category

// N4950 [over.match.oper]/3.4: the relational operators of a type whose
// operator<=> returns weak_ordering are rewritten to use it.
namespace weak_ordering_from_user_operator {
struct Fraction {
  int numerator;
  int denominator;
  std::weak_ordering operator<=>(const Fraction &other) const {
    return numerator * other.denominator <=> other.numerator * denominator;
  }
};

void test() {
  Fraction half{1, 2};
  Fraction two_quarters{2, 4};
  Fraction third{1, 3};
  assert((half <=> two_quarters) == 0);
  assert((third <=> half) < 0);
  assert(third < half);
  assert(half > third);
  assert(half <= two_quarters);
  assert(half >= two_quarters);
  assert(std::max(third, half).denominator == 2);
  assert(std::min(third, half).denominator == 3);
}
} // namespace weak_ordering_from_user_operator

// N4950 [over.match.oper]/3.4: a partial_ordering operator<=> makes every
// relational operator false for unordered operands.
namespace partial_ordering_from_user_operator {
struct Interval {
  int low;
  int high;
  std::partial_ordering operator<=>(const Interval &other) const {
    if (high < other.low) {
      return std::partial_ordering::less;
    }
    if (other.high < low) {
      return std::partial_ordering::greater;
    }
    if (low == other.low && high == other.high) {
      return std::partial_ordering::equivalent;
    }
    return std::partial_ordering::unordered;
  }
};

void test() {
  Interval early{1, 3};
  Interval late{5, 8};
  Interval overlapping{2, 6};
  assert(early < late);
  assert(late > early);
  assert(early <= early);
  assert(!(early < overlapping));
  assert(!(early > overlapping));
  assert(!(early <= overlapping));
  assert(!(early >= overlapping));
  assert((early <=> overlapping) == std::partial_ordering::unordered);
}
} // namespace partial_ordering_from_user_operator

int main() {
  p1_memberwise_in_declaration_order::test();
  p2_common_comparison_category::test();
  weak_ordering_from_user_operator::test();
  partial_ordering_from_user_operator::test();
  return 0;
}

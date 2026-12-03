// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <compare>

// N4950 [cmp.concept]/1: a type is three_way_comparable when it has ==, the
// four relations, and a <=> whose result is a comparison category.
namespace p1_defaulted_three_way {
struct Version {
  int major;
  int minor;
  std::strong_ordering operator<=>(const Version &) const = default;
};

static_assert(std::three_way_comparable<Version>);
static_assert(std::three_way_comparable<Version, std::strong_ordering>);

void test() {
  Version old_version{1, 9};
  Version new_version{2, 0};
  std::strong_ordering order = old_version <=> new_version;
  assert(order < 0);
  assert((new_version <=> old_version) > 0);
  assert((old_version <=> old_version) == 0);
  assert(old_version == old_version);
  assert(old_version < new_version);
  assert(new_version >= old_version);
}
} // namespace p1_defaulted_three_way

// N4950 [cmp.concept]/1: the type may write <=> and == itself.
namespace p1_user_written_three_way {
static int three_way_calls = 0;

struct Money {
  int cents;
  bool operator==(const Money &other) const { return cents == other.cents; }
  std::strong_ordering operator<=>(const Money &other) const {
    ++three_way_calls;
    return cents <=> other.cents;
  }
};

static_assert(std::three_way_comparable<Money>);

void test() {
  Money small{150};
  Money large{900};
  assert((small <=> large) < 0);
  assert(small < large);
  assert(large > small);
  assert(small <= small);
  assert(large >= small);
  assert(three_way_calls == 5);
  assert(small == small);
  assert(three_way_calls == 5);
}
} // namespace p1_user_written_three_way

// N4950 [cmp.concept]/1: the category of <=> may be weaker than
// strong_ordering, and is then the strongest category the type models.
namespace p1_weaker_category {
struct Temperature {
  double degrees;
  bool operator==(const Temperature &other) const {
    return degrees == other.degrees;
  }
  std::partial_ordering operator<=>(const Temperature &other) const {
    return degrees <=> other.degrees;
  }
};

static_assert(std::three_way_comparable<Temperature>);
static_assert(!std::three_way_comparable<Temperature, std::strong_ordering>);

void test() {
  Temperature cold{-5.0};
  Temperature warm{21.5};
  std::partial_ordering order = cold <=> warm;
  assert(order < 0);
  assert(cold < warm);
  assert(warm >= cold);
}
} // namespace p1_weaker_category

// N4950 [cmp.concept]/1: without ==, a type with <=> is not
// three_way_comparable, though its relations still work.
namespace p1_three_way_without_equality {
struct Rank {
  int value;
  std::strong_ordering operator<=>(const Rank &other) const {
    return value <=> other.value;
  }
};

static_assert(!std::three_way_comparable<Rank>);

void test() {
  Rank low{1};
  Rank high{2};
  assert((low <=> high) < 0);
  assert(low < high);
  assert(high >= low);
}
} // namespace p1_three_way_without_equality

int main() {
  p1_defaulted_three_way::test();
  p1_user_written_three_way::test();
  p1_weaker_category::test();
  p1_three_way_without_equality::test();
  return 0;
}

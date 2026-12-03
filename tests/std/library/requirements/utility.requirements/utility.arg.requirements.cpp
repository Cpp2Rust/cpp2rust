// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <algorithm>
#include <cassert>
#include <compare>
#include <map>
#include <utility>
#include <vector>

// N4950 [utility.arg.requirements] Table 29 (Cpp17LessThanComparable): a < b
// is a strict weak ordering, and is the only operation the library uses to
// order values.
namespace table29_member_operator {
static int less_calls = 0;

struct Version {
  int major;
  int minor;
  bool operator<(const Version &other) const {
    ++less_calls;
    return major < other.major ||
           (major == other.major && minor < other.minor);
  }
};

void test() {
  Version old_version{1, 4};
  Version new_version{2, 0};
  assert(std::max(old_version, new_version).major == 2);
  assert(std::min(old_version, new_version).major == 1);
  assert(less_calls == 2);

  std::vector<Version> versions{{2, 1}, {1, 9}, {2, 0}};
  std::sort(versions.begin(), versions.end());
  assert(versions[0].major == 1 && versions[0].minor == 9);
  assert(versions[1].major == 2 && versions[1].minor == 0);
  assert(versions[2].major == 2 && versions[2].minor == 1);
  assert(std::max_element(versions.begin(), versions.end())->minor == 1);

  std::map<Version, int> downloads;
  downloads[new_version] = 7;
  downloads[old_version] = 3;
  downloads[new_version] += 1;
  assert(downloads.size() == 2);
  assert(downloads.begin()->second == 3);
  assert(downloads[new_version] == 8);
}
} // namespace table29_member_operator

// N4950 [utility.arg.requirements] Table 29: the requirement is on the
// expression a < b, whichever way the operator is declared.
namespace table29_other_operator_shapes {
struct Weight {
  int grams;
  bool operator<(Weight other) const { return grams < other.grams; }
};

struct Height {
  int millimeters;
};

bool operator<(const Height &lhs, const Height &rhs) {
  return lhs.millimeters < rhs.millimeters;
}

struct Depth {
  int millimeters;
  std::strong_ordering operator<=>(const Depth &other) const {
    return millimeters <=> other.millimeters;
  }
};

void test() {
  assert(std::max(Weight{3}, Weight{5}).grams == 5);
  assert(std::min(Height{30}, Height{50}).millimeters == 30);
  assert(std::max(Depth{7}, Depth{4}).millimeters == 7);
}
} // namespace table29_other_operator_shapes

// N4950 [pairs.spec]/3: pairs are ordered by their first members, and by
// their second members if the first ones are equivalent, using operator< of
// the members.
namespace pairs_spec_p3_members_order_pairs {
struct Rank {
  int value;
  bool operator<(const Rank &other) const { return value < other.value; }
};

void test() {
  std::pair<Rank, int> low{Rank{1}, 9};
  std::pair<Rank, int> high{Rank{2}, 0};
  std::pair<Rank, int> high_later{Rank{2}, 5};
  assert(low < high);
  assert(high < high_later);
  assert(high_later > low);
  assert(low <= high);
  assert(high_later >= high);
  assert(!(high < low));
  assert(std::max(low, high).second == 0);
}
} // namespace pairs_spec_p3_members_order_pairs

int main() {
  table29_member_operator::test();
  table29_other_operator_shapes::test();
  pairs_spec_p3_members_order_pairs::test();
  return 0;
}

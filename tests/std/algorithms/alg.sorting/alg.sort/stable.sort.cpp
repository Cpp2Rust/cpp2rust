// ADDITIONAL_COMPILE_FLAGS: -std=c++17
#include <algorithm>
#include <cassert>
#include <vector>

// N4950 [stable.sort]/4: stable_sort(first, last, comp) sorts the range with
// comp, and keeps the relative order of equivalent elements; comp is a pointer
// to a function.
namespace p4_function_pointer {
struct Item {
  int key;
  int payload;
};

bool by_key(const Item &a, const Item &b) { return a.key < b.key; }

void test() {
  std::vector<Item> v = {{3, 0}, {1, 1}, {3, 2}, {2, 3}, {1, 4}};
  std::stable_sort(v.begin(), v.end(), by_key);
  assert(v[0].key == 1 && v[0].payload == 1);
  assert(v[1].key == 1 && v[1].payload == 4);
  assert(v[2].key == 2 && v[2].payload == 3);
  assert(v[3].key == 3 && v[3].payload == 0);
  assert(v[4].key == 3 && v[4].payload == 2);
}
} // namespace p4_function_pointer

// N4950 [stable.sort]/4: comp is an object of a class with operator().
namespace p4_function_object {
struct Descending {
  bool operator()(const int &a, const int &b) const { return a > b; }
};

void test() {
  std::vector<int> v = {2, 5, 1, 4, 3};
  std::stable_sort(v.begin(), v.end(), Descending{});
  assert(v[0] == 5 && v[1] == 4 && v[2] == 3 && v[3] == 2 && v[4] == 1);
}
} // namespace p4_function_object

// N4950 [alg.sorting.general]/2: the result of comp is contextually converted
// to bool, so it does not have to be a bool.
namespace p4_int_result {
struct ByRemainder {
  int divisor;
  int operator()(const int &a, const int &b) const {
    return a % divisor < b % divisor;
  }
};

void test() {
  std::vector<int> v = {5, 3, 4, 6, 7};
  std::stable_sort(v.begin(), v.end(), ByRemainder{3});
  assert(v[0] == 3 && v[1] == 6 && v[2] == 4 && v[3] == 7 && v[4] == 5);
}
} // namespace p4_int_result

int main() {
  p4_function_pointer::test();
  p4_function_object::test();
  p4_int_result::test();
  return 0;
}

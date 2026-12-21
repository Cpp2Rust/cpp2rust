// ADDITIONAL_COMPILE_FLAGS: -std=c++20
#include <cassert>
#include <vector>

// N4950 [vector.erasure]/1: erase(c, value) removes the elements equal to value
// and returns how many it removed.
namespace p1_erase_ints {
void test() {
  std::vector<int> v = {1, 2, 1, 3, 1};
  assert(std::erase(v, 1) == 3);
  assert(v.size() == 2 && v[0] == 2 && v[1] == 3);
  assert(std::erase(v, 4) == 0);
  assert(v.size() == 2);
}
} // namespace p1_erase_ints

// N4950 [vector.erasure]/1: erase(c, value) compares with the operator== of
// the element type and keeps the order of the remaining elements.
namespace p1_erase_records {
struct Item {
  int key;
  int payload;
  bool operator==(const Item &other) const { return key == other.key; }
};

void test() {
  std::vector<Item> v = {{1, 10}, {2, 20}, {1, 30}, {3, 40}};
  assert(std::erase(v, Item{1, 0}) == 2);
  assert(v.size() == 2);
  assert(v[0].key == 2 && v[0].payload == 20);
  assert(v[1].key == 3 && v[1].payload == 40);
}
} // namespace p1_erase_records

// N4950 [vector.erasure]/2: erase_if(c, pred) removes the elements for which
// pred returns true; pred is a pointer to a function.
namespace p2_erase_if_function_pointer {
bool is_odd(const int &value) { return value % 2 != 0; }

bool is_negative(int value) { return value < 0; }

void test() {
  std::vector<int> v = {1, 2, 3, 4, 5};
  assert(std::erase_if(v, is_odd) == 3);
  assert(v.size() == 2 && v[0] == 2 && v[1] == 4);
  assert(std::erase_if(v, is_negative) == 0);
  assert(v.size() == 2);
}
} // namespace p2_erase_if_function_pointer

// N4950 [vector.erasure]/2: pred is an object of a class with operator(), and
// keeps the order of the remaining elements.
namespace p2_erase_if_function_object {
struct Item {
  int key;
  int payload;
};

struct KeyIs {
  int key;
  bool operator()(const Item &item) const { return item.key == key; }
};

void test() {
  std::vector<Item> v = {{1, 10}, {2, 20}, {1, 30}, {3, 40}};
  assert(std::erase_if(v, KeyIs{1}) == 2);
  assert(v.size() == 2);
  assert(v[0].key == 2 && v[0].payload == 20);
  assert(v[1].key == 3 && v[1].payload == 40);
}
} // namespace p2_erase_if_function_object

// N4950 [algorithms.requirements]/6: the result of pred is contextually
// converted to bool, so it does not have to be a bool.
namespace p2_erase_if_int_result {
struct Remainder {
  int divisor;
  int operator()(int &value) const { return value % divisor; }
};

void test() {
  std::vector<int> v = {3, 4, 6, 7, 9};
  assert(std::erase_if(v, Remainder{3}) == 2);
  assert(v.size() == 3 && v[0] == 3 && v[1] == 6 && v[2] == 9);
}
} // namespace p2_erase_if_int_result

int main() {
  p1_erase_ints::test();
  p1_erase_records::test();
  p2_erase_if_function_pointer::test();
  p2_erase_if_function_object::test();
  p2_erase_if_int_result::test();
  return 0;
}

#include <cassert>
#include <cstddef>
#include <iterator>
#include <vector>

// N4950 [vector.modifiers]/2: if an exception is thrown while inserting a
// single element at the end and T is Cpp17CopyInsertable or
// is_nothrow_move_constructible_v<T> is true, there are no effects. So
// reallocation moves the elements when the move constructor cannot throw.
namespace p2_push_back_nothrow_move {
struct Element {
  int value;
  int moves = 0;
  int copies = 0;
  Element(int value) : value(value) {}
  Element(const Element &other)
      : value(other.value), moves(other.moves), copies(other.copies + 1) {}
  Element(Element &&other) noexcept
      : value(other.value), moves(other.moves + 1), copies(other.copies) {}
};

void test() {
  std::vector<Element> v;
  v.push_back(Element(1));
  v.push_back(Element(2));
  assert(v[0].value == 1 && v[0].moves == 2 && v[0].copies == 0);
  assert(v[1].value == 2 && v[1].moves == 1 && v[1].copies == 0);
}
} // namespace p2_push_back_nothrow_move

// N4950 [vector.modifiers]/2: when the move constructor can throw and T is
// Cpp17CopyInsertable, reallocation copies the elements.
namespace p2_push_back_throwing_move_copyable {
struct Element {
  int value;
  int moves = 0;
  int copies = 0;
  Element(int value) : value(value) {}
  Element(const Element &other)
      : value(other.value), moves(other.moves), copies(other.copies + 1) {}
  Element(Element &&other)
      : value(other.value), moves(other.moves + 1), copies(other.copies) {}
};

void test() {
  std::vector<Element> v;
  v.push_back(Element(1));
  v.push_back(Element(2));
  assert(v[0].value == 1 && v[0].moves == 1 && v[0].copies == 1);
  assert(v[1].value == 2 && v[1].moves == 1 && v[1].copies == 0);
}
} // namespace p2_push_back_throwing_move_copyable

// N4950 [vector.modifiers]/2: when T is not Cpp17CopyInsertable, reallocation
// moves the elements even if the move constructor can throw.
namespace p2_push_back_throwing_move_not_copyable {
struct Element {
  int value;
  int moves = 0;
  Element(int value) : value(value) {}
  Element(const Element &) = delete;
  Element(Element &&other) : value(other.value), moves(other.moves + 1) {}
};

void test() {
  std::vector<Element> v;
  v.push_back(Element(1));
  v.push_back(Element(2));
  assert(v[0].value == 1 && v[0].moves == 2);
  assert(v[1].value == 2 && v[1].moves == 1);
}
} // namespace p2_push_back_throwing_move_not_copyable

// N4950 [vector.modifiers]/2: a vector is nothrow move constructible, so
// reallocating a vector of vectors moves the inner vectors and does not copy
// their elements.
namespace p2_push_back_vector_of_vectors {
struct Element {
  int copies = 0;
  Element() = default;
  Element(const Element &other) : copies(other.copies + 1) {}
  Element(Element &&other) : copies(other.copies) {}
};

void test() {
  std::vector<Element> inner(1);
  std::vector<std::vector<Element>> v;
  v.push_back(inner);
  v.push_back(inner);
  assert(v[0][0].copies == 1);
  assert(v[1][0].copies == 1);
}
} // namespace p2_push_back_vector_of_vectors

// N4950 [vector.modifiers]/5: erase(first, last) calls the destructor of T as
// many times as elements are erased, and the assignment operator of T as many
// times as elements follow the erased ones.
namespace p5_erase_range_counts {
int destructions = 0;
int assignments = 0;

struct Element {
  int value;
  Element(int value) : value(value) {}
  Element(const Element &other) : value(other.value) {}
  Element &operator=(const Element &other) {
    value = other.value;
    ++assignments;
    return *this;
  }
  ~Element() { ++destructions; }
};

void test() {
  std::vector<Element> v;
  v.reserve(5);
  for (int i = 0; i < 5; ++i) {
    v.push_back(Element(i));
  }
  destructions = 0;
  assignments = 0;
  v.erase(v.begin() + 1, v.begin() + 3);
  assert(destructions == 2);
  assert(assignments == 2);
  assert(v.size() == 3 && v[0].value == 0 && v[1].value == 3 &&
         v[2].value == 4);
}
} // namespace p5_erase_range_counts

// N4950 [vector.modifiers]/1: without reallocation, insert is linear in the
// number of elements inserted plus the distance to the end, also for input
// iterators. So the elements after the position move as many times when 16
// elements are inserted as when 4 are, not once per inserted element.
namespace p1_insert_input_iterators_linear {
struct Input {
  using iterator_category = std::input_iterator_tag;
  using value_type = int;
  using difference_type = std::ptrdiff_t;
  using pointer = int *;
  using reference = int &;

  int *p;

  int &operator*() const { return *p; }

  Input &operator++() {
    ++p;
    return *this;
  }

  Input operator++(int) {
    Input old = *this;
    ++p;
    return old;
  }

  bool operator==(const Input &other) const { return p == other.p; }

  bool operator!=(const Input &other) const { return p != other.p; }
};

struct Element {
  int value;
  int moves = 0;
  Element(int value) : value(value) {}
  Element(const Element &other) : value(other.value), moves(other.moves) {}
  Element(Element &&other) noexcept
      : value(other.value), moves(other.moves + 1) {}
  Element &operator=(const Element &other) {
    value = other.value;
    moves = other.moves;
    return *this;
  }
  Element &operator=(Element &&other) noexcept {
    value = other.value;
    moves = other.moves + 1;
    return *this;
  }
};

int max_tail_moves(int *first, int *last) {
  std::vector<Element> v;
  v.reserve(32);
  v.push_back(Element(0));
  v.push_back(Element(1));
  v.push_back(Element(2));
  v[1].moves = 0;
  v[2].moves = 0;
  v.insert(v.begin() + 1, Input{first}, Input{last});
  std::size_t n = last - first;
  assert(v.size() == n + 3);
  assert(v[0].value == 0 && v[1].value == *first && v[n].value == *(last - 1));
  assert(v[n + 1].value == 1 && v[n + 2].value == 2);
  return v[n + 1].moves > v[n + 2].moves ? v[n + 1].moves : v[n + 2].moves;
}

void test() {
  int src[16];
  for (int i = 0; i < 16; ++i) {
    src[i] = 10 + i;
  }
  assert(max_tail_moves(src, src + 4) == max_tail_moves(src, src + 16));
}
} // namespace p1_insert_input_iterators_linear

int main() {
  p2_push_back_nothrow_move::test();
  p2_push_back_throwing_move_copyable::test();
  p2_push_back_throwing_move_not_copyable::test();
  p2_push_back_vector_of_vectors::test();
  p5_erase_range_counts::test();
  p1_insert_input_iterators_linear::test();
  return 0;
}

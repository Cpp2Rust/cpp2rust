#include <cassert>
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

int main() {
  p2_push_back_nothrow_move::test();
  p2_push_back_throwing_move_copyable::test();
  p2_push_back_throwing_move_not_copyable::test();
  p2_push_back_vector_of_vectors::test();
  return 0;
}

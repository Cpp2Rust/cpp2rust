// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>

// N4950 [dcl.init.aggr]/4.2: each explicitly initialized element of an
// aggregate is copy-initialized from the corresponding initializer-clause.
namespace p4_2_elements_from_initializer_clauses {
int copies = 0;

struct S {
  int value;
  S(int v = 0) : value(v) {}
  S(const S &other) : value(other.value + 100) { ++copies; }
};

struct Pair {
  S first;
  S second;
};

struct Mixed {
  int number;
  S object;
};

struct Outer {
  Pair pair;
  S last;
};

struct Holder {
  Pair pair;
  Holder(int v) : pair{S(v), S(v + 1)} {}
};

Pair make_explicit(int v) { return Pair{S(v), S(v + 1)}; }

Pair make_braced(int v) { return {S(v), S(v + 1)}; }

int sum(const Pair &pair) { return pair.first.value + pair.second.value; }

void test() {
  Pair local{S(1), S(2)};
  assert(local.first.value == 1);
  assert(local.second.value == 2);

  Pair copy_list = {S(3), 4};
  assert(copy_list.first.value == 3);
  assert(copy_list.second.value == 4);

  Pair from_explicit = make_explicit(5);
  assert(from_explicit.first.value == 5);
  assert(from_explicit.second.value == 6);

  Pair from_braced = make_braced(7);
  assert(from_braced.first.value == 7);
  assert(from_braced.second.value == 8);

  assert((Pair{S(9), S(10)}.second.value == 10));
  assert((sum(Pair{S(11), S(12)}) == 23));

  Mixed mixed{13, S(14)};
  assert(mixed.number == 13);
  assert(mixed.object.value == 14);

  Outer outer{Pair{S(15), S(16)}, S(17)};
  assert(outer.pair.first.value == 15);
  assert(outer.pair.second.value == 16);
  assert(outer.last.value == 17);

  Outer elided{{S(18), S(19)}, S(20)};
  assert(elided.pair.first.value == 18);
  assert(elided.last.value == 20);

  Holder holder(21);
  assert(holder.pair.first.value == 21);
  assert(holder.pair.second.value == 22);

  bool yes = true;
  Pair chosen = yes ? Pair{S(23), S(24)} : Pair{S(25), S(26)};
  assert(chosen.first.value == 23);

  Pair *allocated = new Pair{S(27), S(28)};
  assert(allocated->second.value == 28);
  delete allocated;

  assert(copies == 0);
}
} // namespace p4_2_elements_from_initializer_clauses

// N4950 [dcl.init.aggr]/4.2: the elements of an array are copy-initialized
// from the corresponding initializer-clauses.
namespace p4_2_array_elements_from_initializer_clauses {
int copies = 0;

struct S {
  int value;
  S(int v = 0) : value(v) {}
  S(const S &other) : value(other.value + 100) { ++copies; }
};

struct Pair {
  S first;
  S second;
};

struct WithArray {
  S items[2];
};

int second_of(const S (&items)[2]) { return items[1].value; }

void test() {
  S items[2] = {S(1), S(2)};
  assert(items[0].value == 1);
  assert(items[1].value == 2);

  S converted[2] = {3, S(4)};
  assert(converted[0].value == 3);
  assert(converted[1].value == 4);

  Pair pairs[2] = {{S(5), S(6)}, {S(7), S(8)}};
  assert(pairs[0].second.value == 6);
  assert(pairs[1].first.value == 7);

  S grid[2][2] = {{S(9), S(10)}, {S(11), S(12)}};
  assert(grid[0][1].value == 10);
  assert(grid[1][0].value == 11);

  WithArray holder{{S(13), S(14)}};
  assert(holder.items[0].value == 13);
  assert(holder.items[1].value == 14);

  assert((second_of({S(15), S(16)}) == 16));

  assert(copies == 0);
}
} // namespace p4_2_array_elements_from_initializer_clauses

// N4950 [dcl.init.aggr]/5.2: an element that is not explicitly initialized
// and has no default member initializer is copy-initialized from an empty
// initializer list.
namespace p5_2_remaining_elements_from_empty_list {
int copies = 0;

struct S {
  int value;
  S(int v = 7) : value(v) {}
  S(const S &other) : value(other.value + 100) { ++copies; }
};

struct Pair {
  S first;
  S second;
};

void test() {
  S filled[4] = {S(1)};
  assert(filled[0].value == 1);
  assert(filled[1].value == 7);
  assert(filled[3].value == 7);

  S empty[3] = {};
  assert(empty[0].value == 7);
  assert(empty[2].value == 7);

  Pair partial{S(2)};
  assert(partial.first.value == 2);
  assert(partial.second.value == 7);

  Pair pairs[3] = {{S(3), S(4)}};
  assert(pairs[0].second.value == 4);
  assert(pairs[2].first.value == 7);

  assert(copies == 0);
}
} // namespace p5_2_remaining_elements_from_empty_list

int main() {
  p4_2_elements_from_initializer_clauses::test();
  p4_2_array_elements_from_initializer_clauses::test();
  p5_2_remaining_elements_from_empty_list::test();
  return 0;
}

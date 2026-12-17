// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>

// N4950 [class.dtor]/5: a destructor can be invoked for a const, volatile or
// const volatile object. const and volatile semantics are not applied on an
// object under destruction.
namespace p5_cv_semantics_not_applied_under_destruction {
int log[4];
int next = 0;

struct Recorder {
  int value;

  Recorder(int value) : value(value) {}

  void record() {
    value += 10;
    log[next++] = value;
  }

  ~Recorder() { record(); }
};

void test() {
  {
    const Recorder c(1);
    volatile Recorder v(2);
    const volatile Recorder cv(3);
    Recorder plain(4);
    assert(next == 0);
  }
  assert(next == 4);
  assert(log[0] == 14 && log[1] == 13 && log[2] == 12 && log[3] == 11);
}
} // namespace p5_cv_semantics_not_applied_under_destruction

// N4950 [class.dtor]/13: destructors for elements of an array are called in
// reverse order of their construction.
namespace p13_array_elements_in_reverse_order {
int order[8];
int next = 0;

struct Tracked {
  int id;

  Tracked(int id) : id(id) {}

  ~Tracked() { order[next++] = id; }
};

int id_of(const Tracked (&elems)[2], int i) { return elems[i].id; }

struct Holder {
  Tracked elems[2] = {Tracked(1), Tracked(2)};
};

void reset() { next = 0; }

void local_array() {
  reset();
  {
    Tracked elems[3] = {Tracked(1), Tracked(2), Tracked(3)};
    assert(next == 0);
  }
  assert(next == 3);
  assert(order[0] == 3 && order[1] == 2 && order[2] == 1);
}

void nested_local_array() {
  reset();
  {
    Tracked elems[2][2] = {{Tracked(1), Tracked(2)}, {Tracked(3), Tracked(4)}};
    assert(next == 0);
  }
  assert(next == 4);
  assert(order[0] == 4 && order[1] == 3 && order[2] == 2 && order[3] == 1);
}

void member_array() {
  reset();
  {
    Holder holder;
    assert(next == 0);
  }
  assert(next == 2);
  assert(order[0] == 2 && order[1] == 1);
}

void array_temporary() {
  reset();
  assert(id_of({Tracked(1), Tracked(2)}, 1) == 2 && next == 0);
  assert(next == 2);
  assert(order[0] == 2 && order[1] == 1);
}

void test() {
  local_array();
  nested_local_array();
  member_array();
  array_temporary();
}
} // namespace p13_array_elements_in_reverse_order

// N4950 [class.dtor]/14.1: a destructor is invoked implicitly for a
// constructed object with static storage duration at program termination.
namespace p14_1_static_array {
int order[3];
int next = 0;

struct Checker {
  ~Checker() {
    assert(next == 3);
    assert(order[0] == 3 && order[1] == 2 && order[2] == 1);
  }
};

struct Tracked {
  int id;

  Tracked(int id) : id(id) {}

  ~Tracked() { order[next++] = id; }
};

Checker checker;
Tracked elems[3] = {Tracked(1), Tracked(2), Tracked(3)};

void test() { assert(elems[2].id == 3 && next == 0); }
} // namespace p14_1_static_array

int main() {
  p5_cv_semantics_not_applied_under_destruction::test();
  p13_array_elements_in_reverse_order::test();
  p14_1_static_array::test();
  return 0;
}

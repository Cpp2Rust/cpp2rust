// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <algorithm>
#include <cassert>
#include <initializer_list>
#include <string>
#include <utility>
#include <vector>

int destroyed[16];
int destructions;
int constructions;

void reset() {
  destructions = 0;
  constructions = 0;
}

int count() { return destructions; }

struct Tracked {
  int id;
  Tracked(int id) : id(id) { ++constructions; }
  ~Tracked() { destroyed[destructions++] = id; }
  int get() const { return id; }
  int bump() { return ++id; }
};

struct Source {
  int id;
  ~Source() { destroyed[destructions++] = -id; }
  operator Tracked() const { return Tracked(id); }
};

bool operator<(const Tracked &left, const Tracked &right) {
  return left.id < right.id;
}

int operator+(const Tracked &left, const Tracked &right) {
  return left.id + right.id;
}

Tracked make(int id) { return Tracked(id); }

int id_of(const Tracked &tracked) { return tracked.id; }

const Tracked &identity(const Tracked &tracked) { return tracked; }

const int &same(const int &value) { return value; }

// N4950 [class.temporary]/2.1: a temporary is materialized when a reference
// binds to a prvalue, including one of scalar type or one produced by an
// implicit conversion.
namespace p2_1_reference_binds_to_prvalue {
void test() {
  reset();
  int seen = same(5);
  assert(seen == 5);
  seen = same(2.5);
  assert(seen == 2);
  bool alive = id_of(1) == 1 && count() == 0;
  assert(alive);
  assert(count() == 1 && destroyed[0] == 1);
  {
    Tracked local(7);
    alive = id_of(auto(local)) == 7 && count() == 1;
    assert(alive && count() == 2 && destroyed[1] == 7);
  }
}
} // namespace p2_1_reference_binds_to_prvalue

// N4950 [class.temporary]/2.2: a temporary is materialized when performing
// member access on a class prvalue.
namespace p2_2_member_access_on_prvalue {
void test() {
  reset();
  int id = Tracked(1).id;
  assert(id == 1 && count() == 1);
  bool alive = make(2).get() == 2 && count() == 1;
  assert(alive);
  assert(count() == 2 && destroyed[1] == 2);
  int bumped = make(3).bump();
  assert(bumped == 4 && count() == 3 && destroyed[2] == 4);
}
} // namespace p2_2_member_access_on_prvalue

// N4950 [class.temporary]/2.3: a temporary is materialized when performing an
// array-to-pointer conversion or subscripting on an array prvalue.
namespace p2_3_subscript_on_array_prvalue {
using Pair = Tracked[2];

void test() {
  reset();
  int id = Pair{Tracked(1), Tracked(2)}[1].id;
  assert(id == 2 && count() == 2);
  assert(destroyed[0] == 2 && destroyed[1] == 1);
  bool alive = (Pair{Tracked(3), Tracked(4)} + 1)->id == 4 && count() == 2;
  assert(alive && count() == 4);
  assert(destroyed[2] == 4 && destroyed[3] == 3);
}
} // namespace p2_3_subscript_on_array_prvalue

// N4950 [class.temporary]/2.4: a temporary array is materialized when an
// std::initializer_list is initialized from a braced-init-list.
namespace p2_4_initializer_list {
int sum_of(std::initializer_list<Tracked> list) {
  int sum = 0;
  for (const Tracked &tracked : list) {
    sum += tracked.id;
  }
  return sum;
}

void test() {
  reset();
  bool alive = sum_of({Tracked(1), Tracked(2)}) == 3 && count() == 0;
  assert(alive);
  assert(count() == 2 && destroyed[0] == 2 && destroyed[1] == 1);
}
} // namespace p2_4_initializer_list

// N4950 [class.temporary]/2.5, [dcl.type.decltype]/2: no temporary is created
// for an unevaluated operand or the operand of decltype.
namespace p2_5_unevaluated_operand {
void test() {
  reset();
  assert(sizeof(make(1)) == sizeof(Tracked));
  decltype(make(3)) declared = make(4);
  assert(declared.id == 4 && constructions == 1 && count() == 0);
}
} // namespace p2_5_unevaluated_operand

// N4950 [class.temporary]/2.6: a temporary is materialized when a prvalue
// appears as a discarded-value expression.
namespace p2_6_discarded_value {
void test() {
  reset();
  Tracked(1);
  assert(count() == 1);
  make(2);
  assert(count() == 2);
  (void)make(3);
  assert(count() == 3 && destroyed[2] == 3);
}
} // namespace p2_6_discarded_value

// N4950 [class.temporary]/2: a prvalue that initializes an object of the same
// type is not materialized.
namespace p2_no_temporary_for_initialization {
int by_value(Tracked tracked) { return tracked.id; }

void test() {
  reset();
  {
    Tracked first = Tracked(1);
    Tracked second = make(2);
    Tracked converted = 4;
    assert(count() == 0 && first.id == 1 && second.id == 2);
    assert(converted.id == 4);
  }
  assert(count() == 3);
  reset();
  int id = by_value(Tracked(3));
  assert(id == 3 && count() == 1);
}
} // namespace p2_no_temporary_for_initialization

// N4950 [class.temporary]/4: a temporary object is destroyed as the last step
// in evaluating the full-expression that contains the point where it was
// created, so a pointer into it stays valid until then.
namespace p4_pointer_into_argument_temporary {
struct Text {
  std::string chars;
  Text(const char *chars) : chars(chars) {}
  const char *data() const { return chars.c_str(); }
};

const char *data_of(const Text &text) { return text.data(); }

Text make() { return Text("hello"); }

void test() {
  char first = *data_of(make());
  assert(first == 'h');
}
} // namespace p4_pointer_into_argument_temporary

// N4950 [class.temporary]/4: a temporary object is destroyed as the last step
// in evaluating the full-expression that contains the point where it was
// created.
namespace p4_destroyed_at_end_of_full_expression {
void test() {
  reset();
  bool alive = id_of(Tracked(1)) == 1 && count() == 0;
  assert(alive);
  assert(count() == 1 && destroyed[0] == 1);
}
} // namespace p4_destroyed_at_end_of_full_expression

// N4950 [class.temporary]/4: a temporary created in one operand of a
// conditional expression is destroyed at the end of the full-expression, not
// at the end of the operand.
namespace p4_pointer_into_conditional_temporary {
struct Text {
  char chars[2];
  Text(char first) : chars{first, 0} {}
  ~Text() { chars[0] = 0; }
  const char *data() const { return chars; }
};

const char *data_of(const Text &text) { return text.data(); }

Text make(char first) { return Text(first); }

void test(bool flag) {
  const char *other = "x";
  char first = *(flag ? data_of(make('h')) : other);
  assert(first == 'h');
}
} // namespace p4_pointer_into_conditional_temporary

// N4950 [class.temporary]/4: a temporary created in one operand of a
// conditional expression lives until the end of the full-expression.
namespace p4_conditional_temporary_lives_to_end {
void test(bool flag) {
  reset();
  bool alive = (flag ? id_of(Tracked(1)) : 0) == 1 && count() == 0;
  assert(alive);
  assert(count() == 1 && destroyed[0] == 1);
}
} // namespace p4_conditional_temporary_lives_to_end

// N4950 [class.temporary]/4: only a temporary that was created is destroyed.
namespace p4_temporary_destroyed_only_if_created {
void test(bool flag) {
  reset();
  bool taken = flag && id_of(Tracked(1)) == 1;
  assert(!taken && count() == 0);
  int seen = flag ? id_of(Tracked(2)) : id_of(Tracked(3));
  assert(seen == 3 && count() == 1 && destroyed[0] == 3);
  bool skipped = !flag || id_of(Tracked(4)) == 4;
  assert(skipped && count() == 1 && constructions == 1);
}
} // namespace p4_temporary_destroyed_only_if_created

// N4950 [class.temporary]/4: a temporary created in the left operand of a
// comma expression lives until the end of the full-expression.
namespace p4_comma_left_operand {
void test() {
  reset();
  int seen = ((void)id_of(Tracked(1)), count());
  assert(seen == 0 && count() == 1);
}
} // namespace p4_comma_left_operand

// N4950 [class.temporary]/4: the condition of a while statement is a
// full-expression, so its temporaries are destroyed on every iteration.
namespace p4_loop_condition {
void test() {
  reset();
  int iterations = 0;
  while (id_of(Tracked(iterations)) < 3) {
    assert(count() == iterations + 1);
    ++iterations;
  }
  assert(iterations == 3 && count() == 4);
}
} // namespace p4_loop_condition

// N4950 [class.temporary]/4: each init-declarator is its own full-expression.
namespace p4_init_declarators {
void test() {
  reset();
  int id = id_of(Tracked(1)), seen = count();
  assert(id == 1 && seen == 1);
}
} // namespace p4_init_declarators

// N4950 [class.temporary]/4: the condition of an if statement is a
// full-expression.
namespace p4_if_condition {
void test() {
  reset();
  if (id_of(Tracked(1)) == 1) {
    assert(count() == 1);
  } else {
    assert(false);
  }
}
} // namespace p4_if_condition

// N4950 [class.temporary]/4: the init-statement, condition and expression of
// a for statement are separate full-expressions.
namespace p4_for_statement {
void test() {
  reset();
  for (int i = id_of(Tracked(0)); i < id_of(Tracked(2));
       i += id_of(Tracked(1))) {
    assert(count() == 2 * i + 2);
  }
  assert(count() == 6);
}
} // namespace p4_for_statement

// N4950 [class.temporary]/4: the operand of a return statement is a
// full-expression.
namespace p4_return_statement {
bool alive_in_return() { return id_of(Tracked(1)) == 1 && count() == 0; }

void test() {
  reset();
  assert(alive_in_return());
  assert(count() == 1);
}
} // namespace p4_return_statement

// N4950 [class.temporary]/4: a temporary created in a default argument
// belongs to the full-expression of the call.
namespace p4_default_argument {
int seen_by(const Tracked &tracked = Tracked(1)) { return count(); }

void test() {
  reset();
  bool alive = seen_by() == 0 && count() == 0;
  assert(alive);
  assert(count() == 1);
}
} // namespace p4_default_argument

// N4950 [class.temporary]/4: each mem-initializer is a full-expression.
namespace p4_mem_initializer {
struct Wrapper {
  int id;
  int seen;
  Wrapper() : id(id_of(Tracked(1))), seen(count()) {}
};

void test() {
  reset();
  Wrapper wrapper;
  assert(wrapper.id == 1 && wrapper.seen == 1);
}
} // namespace p4_mem_initializer

// N4950 [class.temporary]/4: the condition of a switch statement, a condition
// declaration, the init-statement of an if statement and the condition of a
// do statement are full-expressions.
namespace p4_other_conditions {
void test() {
  reset();
  switch (id_of(Tracked(1))) {
  case 1:
    assert(count() == 1);
    break;
  default:
    assert(false);
  }
  if (int id = id_of(Tracked(2))) {
    assert(id == 2 && count() == 2);
  }
  if (int id = id_of(Tracked(3)); id == 3) {
    assert(count() == 3);
  }
  int iterations = 0;
  do {
    ++iterations;
  } while (id_of(Tracked(iterations)) < 2);
  assert(iterations == 2 && count() == 5);
}
} // namespace p4_other_conditions

// N4950 [class.temporary]/4: a statement reached again through goto destroys
// its temporaries every time it is evaluated.
namespace p4_goto {
void test() {
  reset();
  int round = 0;
again:
  bool alive = id_of(Tracked(round)) == round && count() == round;
  assert(alive);
  if (++round < 2) {
    goto again;
  }
  assert(count() == 2);
}
} // namespace p4_goto

// N4950 [class.temporary]/4, [intro.execution]/5.4: the full-expression of an
// init-declarator includes every constituent expression of a braced
// initializer.
namespace p4_braced_initializer {
void test() {
  reset();
  int values[2] = {id_of(Tracked(1)), count()};
  assert(values[0] == 1 && values[1] == 0 && count() == 1);
}
} // namespace p4_braced_initializer

// N4950 [class.temporary]/4, [intro.execution]/3.5: the default member
// initializers used to initialize an aggregate are part of the full-expression
// of its initializer.
namespace p4_default_member_initializer_of_aggregate {
struct Aggregate {
  int id = id_of(Tracked(1));
  int seen = count();
};

void test() {
  reset();
  Aggregate aggregate{};
  assert(aggregate.id == 1 && aggregate.seen == 0 && count() == 1);
}
} // namespace p4_default_member_initializer_of_aggregate

// N4950 [class.temporary]/4, [intro.execution]/5.4: a default member
// initializer used by a constructor is a mem-initializer, and so its own
// full-expression.
namespace p4_default_member_initializer_of_constructor {
struct Defaults {
  int id = id_of(Tracked(1));
  int seen = count();
  Defaults() {}
};

void test() {
  reset();
  Defaults defaults;
  assert(defaults.id == 1 && defaults.seen == 1 && count() == 1);
}
} // namespace p4_default_member_initializer_of_constructor

// N4950 [class.temporary]/4, [intro.execution]/5 (Example 2): temporaries of
// default arguments in an array initialized from a braced list are destroyed
// at the end of the entire initialization.
namespace p4_array_initializer_default_arguments {
struct Element {
  int seen;
  Element(const Tracked &tracked = Tracked(1)) : seen(count()) {}
};

void test() {
  reset();
  Element elements[2] = {Element(), Element()};
  assert(elements[0].seen == 0 && elements[1].seen == 0 && count() == 2);
}
} // namespace p4_array_initializer_default_arguments

// N4950 [class.temporary]/4: a temporary bound to a reference parameter of a
// constructor lives until the end of the init-declarator.
namespace p4_constructor_argument {
struct Wrapper {
  int id;
  int seen;
  Wrapper(const Tracked &tracked) : id(tracked.id), seen(count()) {}
};

void test() {
  reset();
  Wrapper direct(Tracked(1));
  assert(direct.id == 1 && direct.seen == 0 && count() == 1);
  Wrapper copied = Tracked(2);
  assert(copied.id == 2 && copied.seen == 1 && count() == 2);
}
} // namespace p4_constructor_argument

// N4950 [class.temporary]/4, [intro.execution]/4 (Note 1): the statements of
// a lambda body are full-expressions of their own.
namespace p4_lambda_body {
void test() {
  reset();
  auto run = [] { return id_of(Tracked(1)) == 1 && count() == 0; };
  bool inner = run() && count() == 1;
  assert(inner);
}
} // namespace p4_lambda_body

// N4950 [class.temporary]/4: a temporary bound to a reference parameter of a
// lambda lives until the end of the full-expression of the call.
namespace p4_lambda_argument {
void test() {
  reset();
  auto id = [](const Tracked &tracked) { return tracked.id; };
  bool alive = id(Tracked(1)) == 1 && count() == 0;
  assert(alive);
  assert(count() == 1);
}
} // namespace p4_lambda_argument

// N4950 [class.temporary]/4: temporaries passed to overloaded operators and
// library functions live until the end of the full-expression.
namespace p4_operator_and_library_arguments {
void test() {
  reset();
  int sum = Tracked(1) + Tracked(2);
  assert(sum == 3 && count() == 2);
  reset();
  bool alive = std::max(Tracked(1), Tracked(2)).id == 2 && count() == 0;
  assert(alive);
  assert(count() == 2);
  reset();
  {
    std::vector<Tracked> values;
    values.reserve(1);
    values.push_back(Tracked(3));
    assert(count() == 1 && values[0].id == 3);
    std::vector<int> numbers;
    numbers.push_back(5);
    assert(numbers[0] == 5);
  }
  assert(count() == 2);
}
} // namespace p4_operator_and_library_arguments

// N4950 [class.temporary]/4: a temporary is constructed when its expression is
// evaluated, after the side effects sequenced before it.
namespace p4_constructed_at_evaluation {
void test(bool flag) {
  reset();
  bool late =
      constructions == 0 && id_of(Tracked(1)) == 1 && constructions == 1;
  assert(late);
  int seen = flag ? id_of(Tracked(2)) : constructions;
  assert(seen == 1 && constructions == 1 && count() == 1);
}
} // namespace p4_constructed_at_evaluation

// N4950 [class.temporary]/4: only the operand of a conditional expression that
// is evaluated creates its class prvalue.
namespace p4_conditional_prvalue {
void test(bool flag) {
  reset();
  int id = (flag ? make(1) : make(2)).id;
  assert(id == 1 && count() == 1 && destroyed[0] == 1);
}
} // namespace p4_conditional_prvalue

// N4950 [class.temporary]/4: a temporary passed to a member function or
// through a pointer to function lives until the end of the full-expression.
namespace p4_member_function_and_pointer_arguments {
struct Receiver {
  int id_of(const Tracked &tracked) const { return tracked.id; }
};

void test() {
  reset();
  Receiver receiver;
  bool alive = receiver.id_of(Tracked(1)) == 1 && count() == 0;
  assert(alive && count() == 1);
  int (*pointer)(const Tracked &) = ::id_of;
  alive = pointer(Tracked(2)) == 2 && count() == 1;
  assert(alive && count() == 2);
}
} // namespace p4_member_function_and_pointer_arguments

// N4950 [class.temporary]/4: a temporary passed to the constructor in a
// new-expression lives until the end of the full-expression.
namespace p4_new_expression_argument {
struct Wrapper {
  int seen;
  Wrapper(const Tracked &tracked) : seen(count()) {}
};

void test() {
  reset();
  Wrapper *wrapper = new Wrapper(Tracked(1));
  assert(wrapper->seen == 0 && count() == 1);
  delete wrapper;
}
} // namespace p4_new_expression_argument

// N4950 [class.temporary]/4: the initializer of a static local variable is a
// full-expression evaluated once.
namespace p4_static_local_initializer {
bool once() {
  static bool alive = id_of(Tracked(1)) == 1 && count() == 0;
  return alive;
}

void test() {
  reset();
  assert(once() && count() == 1);
  assert(once() && count() == 1 && constructions == 1);
}
} // namespace p4_static_local_initializer

// N4950 [class.temporary]/4: the initializer of a variable with static storage
// duration is a full-expression.
namespace p4_global_initializer {
bool alive = id_of(Tracked(1)) == 1 && count() == 0;
int seen = count();

void test() { assert(alive && seen == 1); }
} // namespace p4_global_initializer

// N4950 [class.temporary]/4, [dcl.init.ref]/5.3: an argument converted by a
// conversion function creates a second temporary, destroyed first.
namespace p4_converted_argument {
void test() {
  reset();
  bool alive = id_of(Source{1}) == 1 && count() == 0;
  assert(alive && count() == 2);
  assert(destroyed[0] == 1 && destroyed[1] == -1);
  alive = id_of({2}) == 2 && count() == 2;
  assert(alive && count() == 3 && destroyed[2] == 2);
}
} // namespace p4_converted_argument

// N4950 [class.temporary]/4: a temporary bound to the parameter of an
// assignment operator is destroyed at the end of the full-expression.
namespace p4_assignment {
void test() {
  reset();
  Tracked target(0);
  target = make(1);
  assert(target.id == 1 && count() == 1 && destroyed[0] == 1);
  target = 2;
  assert(target.id == 2 && count() == 2 && destroyed[1] == 2);
}
} // namespace p4_assignment

// N4950 [class.temporary]/4, [stmt.return]/5: the result object is initialized
// before the temporaries of the return statement are destroyed, and they are
// destroyed before the local variables.
namespace p4_return_order {
struct Snapshot {
  int seen;
  Snapshot(const Tracked &tracked) : seen(count()) {}
};

Snapshot build() {
  Tracked local(1);
  return Snapshot(Tracked(2));
}

void test() {
  reset();
  Snapshot snapshot = build();
  assert(snapshot.seen == 0 && count() == 2);
  assert(destroyed[0] == 2 && destroyed[1] == 1);
}
} // namespace p4_return_order

// N4950 [class.temporary]/4, [intro.execution]/5: the conversion of a condition
// to bool is part of the full-expression and runs before its temporaries are
// destroyed.
namespace p4_contextual_conversion {
struct Truthy {
  Tracked tracked;
  explicit operator bool() const { return count() == 0; }
};

void test() {
  reset();
  if (Truthy{Tracked(1)}) {
    assert(count() == 1);
  } else {
    assert(false);
  }
}
} // namespace p4_contextual_conversion

// N4950 [class.temporary]/4: a lambda-expression is a prvalue, so a closure
// called in place is a temporary, destroyed with its captures at the end of
// the full-expression.
namespace p4_closure_temporary {
void test() {
  reset();
  int id = [tracked = Tracked(1)] { return tracked.id; }();
  assert(id == 1 && count() == 1);
  bool alive = [tracked = Tracked(2)] { return count() == 1; }() &&
               count() == 1;
  assert(alive && count() == 2 && destroyed[1] == 2);
}
} // namespace p4_closure_temporary

// N4950 [class.temporary]/5: a temporary created in a default argument of the
// default constructor of an array element is destroyed before the next
// element is constructed.
namespace p5_default_argument_of_array_element {
struct Element {
  int seen;
  Element(const Tracked &tracked = Tracked(1)) : seen(count()) {}
};

void test() {
  reset();
  Element elements[2];
  assert(elements[0].seen == 0 && elements[1].seen == 1 && count() == 2);
}
} // namespace p5_default_argument_of_array_element

// N4950 [class.temporary]/5: a temporary created in a default argument of the
// copy constructor of an array element is destroyed before the next element
// is copied, when the entire array is copied.
namespace p5_default_argument_of_array_copy {
struct Element {
  int seen;
  Element() : seen(-1) {}
  Element(const Element &other, const Tracked &tracked = Tracked(1))
      : seen(count()) {}
};

struct Box {
  Element elements[2];
};

void test() {
  Box box;
  reset();
  Box copy = box;
  assert(copy.elements[0].seen == 0 && copy.elements[1].seen == 1);
  assert(count() == 2);
}
} // namespace p5_default_argument_of_array_copy

// N4950 [class.temporary]/5: the first context also applies to the elements
// of an array created by a new-expression.
namespace p5_default_argument_of_new_array {
struct Element {
  int seen;
  Element(const Tracked &tracked = Tracked(1)) : seen(count()) {}
};

void test() {
  reset();
  Element *elements = new Element[2];
  assert(elements[0].seen == 0 && elements[1].seen == 1 && count() == 2);
  delete[] elements;
}
} // namespace p5_default_argument_of_new_array

// N4950 [class.temporary]/5, [expr.prim.lambda.capture]: the second context
// also applies to an array captured by copy.
namespace p5_default_argument_of_array_capture {
struct Element {
  int seen;
  Element() : seen(-1) {}
  Element(const Element &other, const Tracked &tracked = Tracked(1))
      : seen(count()) {}
};

void test() {
  Element elements[2];
  reset();
  auto capture = [elements] {
    return elements[0].seen * 10 + elements[1].seen;
  };
  assert(capture() == 1 && count() == 2);
}
} // namespace p5_default_argument_of_array_capture

// N4950 [class.temporary]/6.1: a temporary bound to a reference persists for
// the lifetime of the reference.
namespace p6_1_reference_extends {
void test() {
  reset();
  {
    const Tracked &bound = Tracked(1);
    assert(count() == 0 && bound.id == 1);
  }
  assert(count() == 1 && destroyed[0] == 1);
}
} // namespace p6_1_reference_extends

// N4950 [class.temporary]/6: a reference bound to a base class subobject of a
// temporary extends the complete object.
namespace p6_base_subobject_extends {
struct Derived : Tracked {
  Derived(int id) : Tracked(id) {}
};

void test() {
  reset();
  {
    const Tracked &base = Derived(1);
    assert(count() == 0 && base.id == 1);
  }
  assert(count() == 1);
}
} // namespace p6_base_subobject_extends

// N4950 [class.temporary]/6.6: a reference bound through a const_cast,
// dynamic_cast, reinterpret_cast or explicit type conversion extends the
// temporary.
namespace p6_6_other_casts_extend {
void test() {
  reset();
  {
    const Tracked &constant = const_cast<const Tracked &&>(Tracked(1));
    const Tracked &dynamic =
        dynamic_cast<const Tracked &&>(static_cast<Tracked &&>(Tracked(2)));
    const Tracked &reinterpreted =
        reinterpret_cast<const Tracked &&>(static_cast<Tracked &&>(Tracked(3)));
    const Tracked &explicit_conversion = (const Tracked &)Tracked(4);
    assert(count() == 0);
    assert(constant.id == 1 && dynamic.id == 2);
    assert(reinterpreted.id == 3 && explicit_conversion.id == 4);
  }
  assert(count() == 4);
  assert(destroyed[0] == 4 && destroyed[1] == 3);
  assert(destroyed[2] == 2 && destroyed[3] == 1);
}
} // namespace p6_6_other_casts_extend

// N4950 [class.temporary]/6: an std::initializer_list object extends its
// underlying temporary array (footnote 28).
namespace p6_initializer_list_extends {
void test() {
  reset();
  {
    std::initializer_list<Tracked> list = {Tracked(1), Tracked(2)};
    assert(count() == 0 && list.size() == 2);
  }
  assert(count() == 2 && destroyed[0] == 2 && destroyed[1] == 1);
}
} // namespace p6_initializer_list_extends

// N4950 [class.temporary]/6: a temporary bound to a reference in a loop body
// is created and destroyed on every iteration.
namespace p6_extended_in_loop_body {
void test() {
  reset();
  for (int i = 0; i < 2; ++i) {
    const Tracked &bound = Tracked(i);
    assert(count() == i && bound.id == i);
  }
  assert(count() == 2);
}
} // namespace p6_extended_in_loop_body

// N4950 [class.temporary]/6: a lifetime-extended temporary is destroyed when
// its reference goes out of scope through break, return or goto.
namespace p6_extended_left_early {
int leave_early() {
  const Tracked &bound = Tracked(2);
  if (bound.id == 2) {
    return count();
  }
  return -1;
}

void test() {
  reset();
  for (;;) {
    const Tracked &bound = Tracked(1);
    if (bound.id == 1) {
      break;
    }
  }
  assert(count() == 1);
  assert(leave_early() == 1 && count() == 2);
  {
    const Tracked &bound = Tracked(3);
    if (bound.id == 3) {
      goto out;
    }
  }
out:
  assert(count() == 3 && destroyed[2] == 3);
}
} // namespace p6_extended_left_early

// N4950 [class.temporary]/6: a temporary bound to a reference declared in the
// init-statement of an if statement lives until the end of the if statement.
namespace p6_extended_in_if_init {
void test() {
  reset();
  if (const Tracked &bound = Tracked(1); bound.id == 1) {
    assert(count() == 0);
  }
  assert(count() == 1);
}
} // namespace p6_extended_in_if_init

// N4950 [class.temporary]/6.1, [dcl.init.ref]/5.3, /5.4: a reference
// initialized through a conversion binds to a temporary that is extended,
// while the temporary that was converted is not.
namespace p6_1_converted_initializer {
struct Bits {
  int field : 4;
};

void test() {
  reset();
  {
    const Tracked &converted = Source{1};
    assert(count() == 1 && destroyed[0] == -1 && converted.id == 1);
    const Tracked &constructed = 2;
    const Tracked &listed = {3};
    const double &widened = 4;
    int narrow = 5;
    const long &copied = narrow;
    narrow = 6;
    Bits bits{7};
    const int &field = bits.field;
    bits.field = 1;
    assert(count() == 1 && constructed.id == 2 && listed.id == 3);
    assert(widened == 4.0 && copied == 5 && field == 7);
  }
  assert(count() == 4);
  assert(destroyed[1] == 3 && destroyed[2] == 2 && destroyed[3] == 1);
}
} // namespace p6_1_converted_initializer

// N4950 [class.temporary]/6, [dcl.struct.bind]/1: a structured binding
// declared as a reference extends the temporary it is initialized from.
namespace p6_structured_binding {
void test() {
  reset();
  {
    const auto &[bound] = make(1);
    auto [copied] = make(2);
    assert(count() == 0 && bound == 1 && copied == 2);
  }
  assert(count() == 2 && destroyed[0] == 2 && destroyed[1] == 1);
}
} // namespace p6_structured_binding

// N4950 [class.temporary]/6.4: a reference bound to a member of a temporary
// extends the lifetime of the complete object.
namespace p6_4_member_reference_extends {
void test() {
  reset();
  {
    const int &id = Tracked(1).id;
    assert(count() == 0 && id == 1);
  }
  assert(count() == 1 && destroyed[0] == 1);
}
} // namespace p6_4_member_reference_extends

// N4950 [class.temporary]/6.2, /6.3, /6.5, /6.6, /6.7, /6.8: a reference
// bound through parentheses, array subscripting, a pointer-to-member, a cast,
// a glvalue conditional expression or a glvalue comma expression extends the
// temporary.
namespace p6_2_to_6_8_reference_extends_through {
using Pair = Tracked[2];

void test(bool flag) {
  reset();
  {
    const Tracked &parenthesized = (Tracked(1));
    const Tracked &element = Pair{Tracked(2), Tracked(3)}[0];
    const int &member = Tracked(4).*(&Tracked::id);
    const Tracked &cast = static_cast<const Tracked &>(Tracked(5));
    Tracked &&chosen = flag ? static_cast<Tracked &&>(Tracked(6))
                            : static_cast<Tracked &&>(Tracked(7));
    Tracked &&last = (0, static_cast<Tracked &&>(Tracked(8)));
    assert(count() == 0);
    assert(parenthesized.id == 1 && element.id == 2 && member == 4);
    assert(cast.id == 5 && chosen.id == 6 && last.id == 8);
  }
  assert(count() == 7);
  assert(destroyed[0] == 8 && destroyed[1] == 6 && destroyed[2] == 5);
  assert(destroyed[3] == 4 && destroyed[4] == 3 && destroyed[5] == 2);
  assert(destroyed[6] == 1);
}
} // namespace p6_2_to_6_8_reference_extends_through

// N4950 [class.temporary]/6: lifetime extension applies recursively to a
// reference member of an extended temporary (Note 6).
namespace p6_recursive_extension {
struct Holder {
  const Tracked &tracked;
};

void test() {
  reset();
  {
    const Holder &holder = Holder{Tracked(1)};
    assert(count() == 0 && holder.tracked.id == 1);
  }
  assert(count() == 1);
}
} // namespace p6_recursive_extension

// N4950 [class.temporary]/6.9: a temporary bound to a reference parameter in
// a function call persists until the completion of the full-expression
// containing the call.
namespace p6_9_reference_parameter {
void test() {
  reset();
  bool alive = identity(Tracked(1)).id == 1 && count() == 0;
  assert(alive);
  assert(count() == 1 && destroyed[0] == 1);
}
} // namespace p6_9_reference_parameter

// N4950 [class.temporary]/6.9: a temporary bound to an rvalue reference
// parameter, directly or through std::move, persists until the completion of
// the full-expression containing the call.
namespace p6_9_rvalue_reference_parameter {
int take(Tracked &&tracked) { return tracked.id; }

void test() {
  reset();
  bool alive = take(Tracked(1)) == 1 && count() == 0;
  assert(alive && count() == 1);
  alive = take(std::move(Tracked(2))) == 2 && count() == 1;
  assert(alive && count() == 2);
}
} // namespace p6_9_rvalue_reference_parameter

// N4950 [class.temporary]/6.10: a temporary bound to a reference element of an
// aggregate initialized from a parenthesized expression-list persists only
// until the end of the full-expression.
namespace p6_10_parenthesized_aggregate {
struct Holder {
  const Tracked &tracked;
};

void test() {
  reset();
  {
    const Holder &holder = Holder(Tracked(1));
    (void)holder;
    assert(count() == 1);
  }
  assert(count() == 1);
}
} // namespace p6_10_parenthesized_aggregate

// N4950 [class.temporary]/6.12: a temporary bound to a reference in a
// new-initializer persists until the end of the full-expression.
namespace p6_12_new_initializer {
struct Holder {
  int id;
  const Tracked &tracked;
};

void test() {
  reset();
  Holder *holder = new Holder{1, Tracked(2)};
  assert(count() == 1 && holder->id == 1);
  delete holder;
}
} // namespace p6_12_new_initializer

// N4950 [class.temporary]/7: a temporary created in the for-range-initializer
// persists for the lifetime of the range.
namespace p7_range_initializer {
struct Holder {
  Tracked tracked;
  int values[2];
  const Holder &self() const { return *this; }
};

void test() {
  reset();
  int sum = 0;
  for (int value : Holder{Tracked(1), {2, 3}}.self().values) {
    assert(count() == 0);
    sum += value;
  }
  assert(sum == 5 && count() == 1 && destroyed[0] == 1);
}
} // namespace p7_range_initializer

// N4950 [class.temporary]/7: a temporary bound to a reference parameter of a
// function called in the for-range-initializer persists for the lifetime of
// the range.
namespace p7_reference_argument_extended {
struct Holder {
  Tracked tracked;
  int values[2];
};

const int (&values_in(const Holder &holder))[2] { return holder.values; }

void test() {
  reset();
  int sum = 0;
  for (int value : values_in(Holder{Tracked(1), {2, 3}})) {
    assert(count() == 0);
    sum += value;
  }
  assert(sum == 5 && count() == 1);
}
} // namespace p7_reference_argument_extended

// N4950 [class.temporary]/7, [dcl.init.list]/6: the array of a
// braced-init-list used as the for-range-initializer lives for the whole loop.
namespace p7_braced_range {
void test() {
  reset();
  int sum = 0;
  for (const Tracked &tracked : {Tracked(1), Tracked(2)}) {
    assert(count() == 0);
    sum += tracked.id;
  }
  assert(sum == 3 && count() == 2);
}
} // namespace p7_braced_range

// N4950 [class.temporary]/7: a function parameter object created in the
// for-range-initializer is not extended.
namespace p7_parameter_object_not_extended {
struct Holder {
  Tracked tracked;
};

const int (&values_of(Holder holder))[2] {
  static int values[2] = {2, 3};
  return values;
}

void test() {
  reset();
  int sum = 0;
  for (int value : values_of(Holder{Tracked(1)})) {
    assert(count() == 1);
    sum += value;
  }
  assert(sum == 5 && count() == 1);
}
} // namespace p7_parameter_object_not_extended

// N4950 [class.temporary]/8: temporaries of a full-expression are destroyed
// in the reverse order of the completion of their construction.
namespace p8_reverse_order {
void test() {
  reset();
  int seen = id_of(Tracked(id_of(Tracked(1)) + 1));
  assert(seen == 2 && count() == 2);
  assert(destroyed[0] == 2 && destroyed[1] == 1);
}
} // namespace p8_reverse_order

// N4950 [class.temporary]/8: the reverse order also holds when one of the
// temporaries is created in an operand of a conditional expression.
namespace p8_reverse_order_with_conditional {
void test(bool flag) {
  reset();
  bool both = id_of(Tracked(1)) == 1 && (flag ? id_of(Tracked(2)) : 0) == 2;
  assert(both && count() == 2);
  assert(destroyed[0] == 2 && destroyed[1] == 1);
}
} // namespace p8_reverse_order_with_conditional

// N4950 [class.temporary]/8: a lifetime-extended temporary is destroyed in
// order with the automatic objects around it.
namespace p8_extended_order_with_locals {
void test() {
  reset();
  {
    Tracked first(1);
    const Tracked &bound = Tracked(2);
    Tracked last(3);
    assert(bound.id == 2);
  }
  assert(count() == 3);
  assert(destroyed[0] == 3 && destroyed[1] == 2 && destroyed[2] == 1);
}
} // namespace p8_extended_order_with_locals

// N4950 [class.temporary]/8: a lifetime-extended temporary with static storage
// duration is destroyed in order with the objects of static storage duration
// around it (Example 6).
namespace p8_extended_order_with_statics {
int order[3];
int next;

struct Static {
  int id;
  Static(int id) : id(id) {}
  ~Static() {
    order[next++] = id;
    if (id == 1) {
      assert(next == 3 && order[0] == 3 && order[1] == 2);
    }
  }
};

Static first(1);
const Static &bound = Static(2);
Static last(3);

void test() {
  assert(first.id == 1 && bound.id == 2 && last.id == 3 && next == 0);
}
} // namespace p8_extended_order_with_statics

int main() {
  p2_1_reference_binds_to_prvalue::test();
  p2_2_member_access_on_prvalue::test();
  p2_3_subscript_on_array_prvalue::test();
  p2_4_initializer_list::test();
  p2_5_unevaluated_operand::test();
  p2_6_discarded_value::test();
  p2_no_temporary_for_initialization::test();
  p4_pointer_into_argument_temporary::test();
  p4_destroyed_at_end_of_full_expression::test();
  p4_pointer_into_conditional_temporary::test(true);
  p4_conditional_temporary_lives_to_end::test(true);
  p4_temporary_destroyed_only_if_created::test(false);
  p4_comma_left_operand::test();
  p4_loop_condition::test();
  p4_init_declarators::test();
  p4_if_condition::test();
  p4_for_statement::test();
  p4_return_statement::test();
  p4_default_argument::test();
  p4_mem_initializer::test();
  p4_other_conditions::test();
  p4_goto::test();
  p4_braced_initializer::test();
  p4_default_member_initializer_of_aggregate::test();
  p4_default_member_initializer_of_constructor::test();
  p4_array_initializer_default_arguments::test();
  p4_constructor_argument::test();
  p4_lambda_body::test();
  p4_lambda_argument::test();
  p4_operator_and_library_arguments::test();
  p4_constructed_at_evaluation::test(false);
  p4_conditional_prvalue::test(true);
  p4_member_function_and_pointer_arguments::test();
  p4_new_expression_argument::test();
  p4_static_local_initializer::test();
  p4_global_initializer::test();
  p4_converted_argument::test();
  p4_assignment::test();
  p4_return_order::test();
  p4_contextual_conversion::test();
  p4_closure_temporary::test();
  p5_default_argument_of_array_element::test();
  p5_default_argument_of_array_copy::test();
  p5_default_argument_of_new_array::test();
  p5_default_argument_of_array_capture::test();
  p6_1_reference_extends::test();
  p6_base_subobject_extends::test();
  p6_6_other_casts_extend::test();
  p6_initializer_list_extends::test();
  p6_extended_in_loop_body::test();
  p6_extended_left_early::test();
  p6_extended_in_if_init::test();
  p6_1_converted_initializer::test();
  p6_structured_binding::test();
  p6_4_member_reference_extends::test();
  p6_2_to_6_8_reference_extends_through::test(true);
  p6_recursive_extension::test();
  p6_9_reference_parameter::test();
  p6_9_rvalue_reference_parameter::test();
  p6_10_parenthesized_aggregate::test();
  p6_12_new_initializer::test();
  p7_range_initializer::test();
  p7_reference_argument_extended::test();
  p7_braced_range::test();
  p7_parameter_object_not_extended::test();
  p8_reverse_order::test();
  p8_reverse_order_with_conditional::test(true);
  p8_extended_order_with_locals::test();
  p8_extended_order_with_statics::test();
  return 0;
}

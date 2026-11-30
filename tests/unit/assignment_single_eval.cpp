// ADDITIONAL_COMPILE_FLAGS: -std=c++17
#include <array>
#include <cstdio>
#include <cstdlib>
#include <map>
#include <string>
#include <tuple>
#include <vector>

template <class T> void test() {
  T a[3] = {10, 20, 30};
  int i = 0;
  a[i++] += 5;
  std::printf("void %d %d %d\n", i, int(a[0]), int(a[1]));

  i = 0;
  T sum = (a[i++] += 2);
  std::printf("compound %d %d %d %d\n", i, int(sum), int(a[0]), int(a[1]));

  i = 0;
  T assigned = (a[i++] = 99);
  std::printf("simple %d %d %d %d\n", i, int(assigned), int(a[0]), int(a[1]));

  T plain = 10;
  plain += 5;
  T plain_result = (plain += 2);
  std::printf("plain %d %d\n", int(plain_result), int(plain));

  i = 0;
  a[i] += (i = 1, T(5));
  std::printf("rhs target %d %d %d\n", i, int(a[0]), int(a[1]));

  a[0] = 0;
  T selected = (a[a[0]] += 1);
  std::printf("self compound %d %d %d\n", int(selected), int(a[0]), int(a[1]));
  a[0] = 0;
  selected = (a[a[0]] = 1);
  std::printf("self simple %d %d %d\n", int(selected), int(a[0]), int(a[1]));
}

template <class T> void test_comma() {
  T x = 10;
  int i = 0;
  ((++i, x) += 5);
  std::printf("direct void %d %d\n", i, int(x));
  T result = ((++i, x) += 2);
  std::printf("direct compound %d %d %d\n", i, int(result), int(x));
  result = ((++i, x) = 99);
  std::printf("direct simple %d %d %d\n", i, int(result), int(x));

  T *p = &x;
  ((++i, *p) += 5);
  std::printf("indirect void %d %d\n", i, int(*p));
  result = ((++i, *p) += 2);
  std::printf("indirect compound %d %d %d\n", i, int(result), int(*p));
  result = ((++i, *p) = 99);
  std::printf("indirect simple %d %d %d\n", i, int(result), int(*p));
}

template <class T> void test_reference_members() {
  struct Slot {
    T &value;
  };
  T index = 0, other = 77;
  Slot a[2] = {{index}, {other}};
  a[index].value += 1;
  std::printf("reference void %d %d\n", int(index), int(other));
  index = 0;
  T result = (a[index].value += 1);
  std::printf("reference compound %d %d %d\n", int(index), int(other),
              int(result));
  index = 0;
  result = (a[index].value = 1);
  std::printf("reference simple %d %d %d\n", int(index), int(other),
              int(result));
  index = 0;
  result = (a[index++].value += 1);
  std::printf("reference effect %d %d %d\n", int(index), int(other),
              int(result));
  index = 0;
  result = (a[index].value += (index = 1, T(2)));
  std::printf("reference rhs %d %d %d\n", int(index), int(other), int(result));
  index = 0;
  a[index].value = 1;
  std::printf("reference void simple %d %d\n", int(index), int(other));
}

// The pointers are found with the index they point to.
void test_pointer_elements() {
  int index = 0;
  int *ptrs[2] = {&index, &index};
  *ptrs[index] = 1;
  *ptrs[index] -= 1;
  int result = (*ptrs[index] = 1);
  std::printf("pointer elements %d %d\n", index, result);
  // The pointer is computed with the index it points to.
  int *self = &index;
  self[index - 1] = 0;
  self[index] += 2;
  struct Holder {
    int *p;
  } holder = {&index}, *h = &holder;
  h->p[index - 2] = 3;
  std::printf("pointer offsets %d\n", index);
  // Increments write through the pointers too.
  ++*ptrs[index - 3];
  (*ptrs[index - 4])++;
  self[index - 5]--;
  int value = ++self[index - 4];
  std::printf("pointer increments %d %d\n", index, value);
}

void test_reference_pointer() {
  struct Node {
    Node *&link;
  };
  Node *p = nullptr, *q = nullptr;
  Node first{p}, second{q};
  p = &first;
  q = &first;
  Node *result = (p->link = &second);
  std::printf("reference pointer %d %d\n", p == &second, result == &second);
}

template <class T> void test_reference_subfields() {
  struct Index {
    T value;
  };
  struct Slot {
    Index &ref;
  };
  Index index{0}, other{77};
  Slot a[2] = {{index}, {other}};
  T result = (a[index.value].ref.value += 1);
  std::printf("reference subfield compound %d %d %d\n", int(result),
              int(index.value), int(other.value));
  index.value = 0;
  result = (a[index.value].ref.value = 1);
  std::printf("reference subfield simple %d %d %d\n", int(result),
              int(index.value), int(other.value));
}

void test_captured_alias() {
  short x = 10;
  short *p = &x;
  auto f = [&]() { return (x += (*p = -1, 0.5)); };
  int result = f();
  std::printf("captured outer alias %d %d\n", result, int(x));
}

int global = 10;
int observe_global(int assigned) { return assigned + global; }
int observe(int assigned, const int *stored) { return assigned + *stored; }
struct GlobalRecord {
  struct Inner {
    int value;
  } inner;
} global_record{{10}};
int observe_record(int assigned) {
  return assigned + global_record.inner.value;
}
int targets[2] = {10, 20};
int *cursor = targets;

void test_borrows() {
  std::printf("%d\n", observe_global(global = 99));
  std::printf("%d\n", observe_global(global += 5));
  std::printf("%d\n", observe_global(global = observe(0, &global)));
  static short promoted = 10;
  int assigned = (promoted += (promoted = -1, 0.5));
  std::printf("%d %d\n", assigned, int(promoted));
  short aliased = 10;
  short *alias = &aliased;
  assigned = (aliased += (*alias = -1, 0.5));
  std::printf("%d %d\n", assigned, int(aliased));
  static bool flag = false;
  bool enabled = (flag += (observe(0, &global), 0.5));
  std::printf("%d %d\n", int(enabled), int(flag));
  std::printf("%d\n", observe_record(global_record.inner.value = 99));
  int *shifted = (cursor -= (cursor = targets + 1, 1));
  std::printf("%d %d\n", cursor == targets, shifted == cursor);

  int local = 10;
  std::printf("%d\n", observe(local = 99, &local));
  std::printf("%d\n", observe(local += 5, &local));

  struct Record {
    int value;
  };
  Record record{10};
  std::printf("%d\n", observe(record.value = 99, &record.value));
  std::printf("%d\n", observe(record.value += 5, &record.value));

  struct Link {
    Link *next;
  };
  Link first{&first}, second{&first};
  Link *&selector = first.next;
  Link *selected = (selector->next = &second);
  std::printf("%d %d\n", selected == &second, first.next == &second);

  std::vector<int> values(1, 10);
  std::printf("%d\n", observe(values[0] = 99, &values[0]));
  std::printf("%d\n", observe(values[0] += 5, &values[0]));
}

unsigned selected_values[3] = {0, 20, 30};
struct IndexedBinding {
  template <unsigned I> __attribute__((pure)) unsigned &get() {
    return selected_values[selected_values[0]];
  }
};
namespace std {
template <> struct tuple_size<IndexedBinding> {
  static constexpr unsigned value = 1;
};
template <> struct tuple_element<0, IndexedBinding> {
  using type = unsigned;
};
} // namespace std

void test_binding() {
  IndexedBinding owner;
  auto &[value] = owner;
  unsigned result = (value += 1);
  std::printf("binding compound %u %u\n", result, selected_values[0]);
}

unsigned initializer_target = 10;
unsigned mutate_initializer() {
  initializer_target = 20;
  return 1;
}
unsigned initializer_result = (initializer_target += mutate_initializer());

void test_alias_scopes(short parameter) {
  short *p = &parameter;
  short result = (parameter += (*p = -1, 0.5));
  std::printf("parameter %d %d\n", int(result), int(parameter));
  short local = 10;
  auto mutate = [&local]() {
    local = -1;
    return 0.5;
  };
  result = (local += mutate());
  std::printf("capture %d %d\n", int(result), int(local));
  std::printf("initializer %u %u\n", initializer_result, initializer_target);
}

template <class T> void test_boxed_array() {
  T a[3] = {0, 20, 30};
  T *p = a;
  int i = 0;
  T result = (a[a[i++]] += 1);
  std::printf("boxed compound %d %d %d %d\n", i, int(result), int(a[0]),
              int(*p));
  a[0] = 0;
  i = 0;
  result = (a[a[i++]] = 1);
  std::printf("boxed simple %d %d %d %d\n", i, int(result), int(a[0]), int(*p));
  static T saved[3] = {0, 20, 30};
  result = (saved[saved[0]] += 1);
  std::printf("static array %d %d\n", int(result), int(saved[0]));
}
unsigned global_array[3] = {0, 20, 30};
unsigned global_rows[2][2] = {{0, 10}, {20, 30}};

struct IndexedMember {
  int key;
  unsigned value;
  short promoted;
};
IndexedMember global_members[2] = {{0, 10, 10}, {1, 20, 20}};

#define TEST_MEMBERS(array)                                                    \
  int i = 0;                                                                   \
  unsigned result = (array[array[i++].key].value += 1);                        \
  std::printf("member unsigned %d %u %u %u\n", i, result, array[0].value,      \
              array[1].value);                                                 \
  i = 0;                                                                       \
  array[array[i++].key].promoted += 1;                                         \
  std::printf("member promoted %d %d %d\n", i, int(array[0].promoted),         \
              int(array[1].promoted));                                         \
  i = 0;                                                                       \
  result = (array[array[i++].key].value = 99);                                 \
  std::printf("member simple %d %u %u %u\n", i, result, array[0].value,        \
              array[1].value)

void test_local_members() {
  IndexedMember a[2] = {{0, 10, 10}, {1, 20, 20}};
  IndexedMember *p = a;
  TEST_MEMBERS(a);
  std::printf("member alias %u\n", p->value);
}
void test_global_members() { TEST_MEMBERS(global_members); }
void test_static_members() {
  static IndexedMember a[2] = {{0, 10, 10}, {1, 20, 20}};
  TEST_MEMBERS(a);
}
#undef TEST_MEMBERS

unsigned scoped_values[2] = {10, 20};
unsigned *scoped_pointers[1] = {scoped_values};
struct PointerSelector {
  unsigned *ptr;
};
PointerSelector scoped_record{scoped_values};

void test_scoped_pointer_selectors() {
  int i = 0, j = 1;
  unsigned a = (scoped_pointers[i][j] = 3u);
  static unsigned *saved[1] = {scoped_values};
  unsigned b = (saved[i][j] = 4u);
  unsigned c = (scoped_record.ptr[j] = 5u);
  static PointerSelector saved_record{scoped_values};
  unsigned d = (saved_record.ptr[j] = 6u);
  std::printf("scoped pointers %u %u %u %u %u\n", a, b, c, d, scoped_values[j]);
}

void test_stable_containers() {
  int k = 1;
  unsigned char key = 3;
  std::vector<unsigned char> buf(2, 10);
  buf[k] ^= key;
  std::array<unsigned, 2> a{10, 20};
  a[k] += 1u;
  std::string s = "ab";
  s[k] += 1;
  struct Counts {
    std::vector<unsigned> counts;
  } owner{{10, 20}};
  owner.counts[k] += 1u;
  std::vector<int> v(2, 10);
  std::vector<unsigned> vector_values(2, 10);
  std::vector<unsigned> &vr = vector_values;
  vr[k] += 1u;
  struct Pair {
    unsigned u;
    int f;
  };
  std::vector<Pair> ps(2, Pair{10, 20});
  ps[k].u += 1u;
  int compound = (v[k] += 1);
  int simple = (v[k] = 2);
  int member = (ps[k].f = 4);
  std::vector<std::vector<int>> g(2, std::vector<int>(2, 10));
  int nested = (g[k][k] = 5);
  unsigned row[2] = {10, 20};
  unsigned *pointers[2] = {row, row};
  unsigned **rows = pointers;
  int i = 0, j = 1;
  unsigned indirect = (rows[i][j] = 3u);
  std::printf("containers %u %u %d %u %u %u %d %d %d %d %u\n", unsigned(buf[k]),
              a[k], int(s[k]), owner.counts[k], vr[k], ps[k].u, compound,
              simple, member, nested, indirect);
  // These two unsafe-model value expressions lacked a result on the base.
  auto it = v.begin();
  unsigned iterator_value = (*it += 1u);
  std::map<int, unsigned> m;
  m[k] = 10;
  unsigned mapped_value = (m[k] += 1u);
  std::printf("nonflat values %u %u\n", iterator_value, mapped_value);
}

// A library function can only write to the program's objects through its
// arguments, so puts doesn't write to n, even though it isn't pure, like
// strlen on macOS.
void test_library_call() {
  int n = 0;
  int *p = &n;
  n = (std::puts("library call") >= 0) + 1;
  std::printf("library call %d\n", *p);
}

int main() {
  test_stable_containers();
  test_scoped_pointer_selectors();
  int a[2] = {10, 20};
  int index = 1;
  int value = (a[index] = 99);
  std::printf("stable index %d %d %d %d\n", index, value, a[0], a[1]);
  value = (a[index - 1] = 42);
  std::printf("stable arithmetic %d %d %d\n", value, a[0], a[1]);
  struct Index {
    int value;
  } selector{1};
  value = (a[selector.value] = 88);
  int rows[2][2] = {{1, 2}, {3, 4}};
  int row_value = (rows[index][index] = 55);
  std::printf("stable composite %d %d %d\n", value, a[1], row_value);
  int &alias = a[0];
  alias = 0;
  value = (a[alias] = 1);
  std::printf("aliased index %d %d %d\n", value, a[0], a[1]);
  int *pointer = a;
  int (&reference)[2] = a;
  value = (pointer[index] = 66);
  int reference_value = (reference[index] = 77);
  int deref_value = (*pointer = 55);
  std::printf("stable indirect %d %d %d %d %d\n", value, reference_value,
              deref_value, a[0], a[1]);
  int indices[2] = {1, 0};
  value = (pointer[selector.value] = 55);
  reference_value = (reference[indices[0]] = 44);
  deref_value = (*(pointer + selector.value) = 33);
  std::printf("aggregate selectors %d %d %d %d\n", value, reference_value,
              deref_value, a[1]);
  struct Owner {
    int values[2];
    int index;
  } owner{{0, 20}, 0};
  value = (owner.values[owner.values[0]] = 1);
  reference_value = (owner.values[owner.index] = 11);
  std::printf("owner selectors %d %d %d %d\n", value, reference_value,
              owner.values[0], owner.values[1]);
  Index alias_selector{0};
  int *member_alias = &alias_selector.value;
  value = (member_alias[alias_selector.value] = 1);
  std::printf("member alias %d %d\n", value, alias_selector.value);
  int self_index = 0;
  int *self = &self_index;
  value = (self[self_index] = 1);
  std::printf("aliased indirect %d %d\n", value, self_index);
  int captured_index = 0;
  int *captured_pointer = &captured_index;
  auto assign_captured = [&] {
    return (captured_pointer[captured_index] = 10000);
  };
  value = assign_captured();
  std::printf("captured indirect %d %d\n", value, captured_index);
  test_local_members();
  test_global_members();
  test_static_members();
  test_reference_members<unsigned>();
  test_reference_members<short>();
  test_reference_members<int>();
  test_pointer_elements();
  test_reference_pointer();
  test_reference_subfields<unsigned>();
  test_reference_subfields<short>();
  test_captured_alias();
  test<unsigned>();
  test<short>();
  test<int>();
  test_comma<unsigned>();
  test_comma<short>();
  unsigned values[2] = {10, 20};
  unsigned (&ref)[2] = values;
  int i = 0;
  unsigned result = ((++i, ref)[0] += 5);
  std::printf("array reference %d %u %u\n", i, result, values[0]);
  test_borrows();
  test_binding();
  test_library_call();
  test_alias_scopes(10);
  test_boxed_array<unsigned>();
  test_boxed_array<short>();
  unsigned global_result = (global_array[global_array[0]] += 1);
  std::printf("global array %u %u\n", global_result, global_array[0]);
  i = 0;
  result = (global_rows[global_rows[i++][0]][0] += 1);
  std::printf("nested array %d %u %u %u\n", i, result, global_rows[0][0],
              global_rows[1][0]);
  return 0;
}

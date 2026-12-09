// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <cstddef>

int global_counter = 10;

struct Point {
  int x;
  double y;
};

int take(int value, int *seen) {
  *seen = value;
  return value;
}

// N4950 [expr.post.incr]/1: the value of a postfix ++ expression is the value
// of its operand, which is then modified by adding 1; the result is a prvalue.
namespace p1_result_is_old_value {
void test() {
  int x = 0;
  int old = x++;
  assert(old == 0 && x == 1);
  x++;
  assert(x == 2);
  int &r = x;
  int via_ref = r++;
  assert(via_ref == 2 && x == 3);
  int *px = &x;
  int via_ptr = (*px)++;
  assert(via_ptr == 3 && x == 4);

  unsigned u = ~0u;
  unsigned before = u++;
  assert(before == ~0u && u == 0u);

  char c = 'a';
  char c_old = c++;
  assert(c_old == 'a' && c == 'b');

  double d = 1.5;
  double d_old = d++;
  assert(d_old == 1.5 && d == 2.5);

  int g_old = global_counter++;
  assert(g_old == 10 && global_counter == 11);

  Point pt{1, 0.5};
  Point *pp = &pt;
  int field_old = pp->x++;
  assert(field_old == 1 && pt.x == 2);
  pt.y++;
  assert(pt.y == 1.5);

  int a[3] = {1, 2, 3};
  int i = 0;
  int elem_old = a[i++]++;
  assert(elem_old == 1 && a[0] == 2 && i == 1);

  int *p = a;
  int first = *p++;
  assert(first == 2 && p == a + 1);
  *p++ = 7;
  assert(a[1] == 7 && p == a + 2);

  int *q = a;
  int **qq = &q;
  int *q_old = (*qq)++;
  assert(q_old == a && q == a + 1);

  int seen = 0;
  int passed = take(x++, &seen);
  assert(passed == 4 && seen == 4 && x == 5);

  int sum = 0;
  for (std::size_t k = 0; k < 3; k++) {
    sum += static_cast<int>(k);
  }
  assert(sum == 3);
}
} // namespace p1_result_is_old_value

// N4950 [expr.post.incr]/2: the operand of postfix -- is decremented
// analogously to postfix ++.
namespace p2_decrement {
void test() {
  int n = 3;
  int iterations = 0;
  while (n--) {
    ++iterations;
  }
  assert(iterations == 3 && n == -1);

  unsigned u = 0;
  unsigned u_old = u--;
  assert(u_old == 0 && u == ~0u);

  double d = 0.5;
  double d_old = d--;
  assert(d_old == 0.5 && d == -0.5);

  int g_old = global_counter--;
  assert(g_old == 11 && global_counter == 10);

  Point pt{5, 2.0};
  Point *pp = &pt;
  int field_old = pp->x--;
  assert(field_old == 5 && pt.x == 4);

  int a[3] = {1, 2, 3};
  int *p = a + 2;
  int last = *p--;
  assert(last == 3 && p == a + 1);
  int *q = p--;
  assert(q == a + 1 && p == a);
}
} // namespace p2_decrement

int main() {
  p1_result_is_old_value::test();
  p2_decrement::test();
  return 0;
}

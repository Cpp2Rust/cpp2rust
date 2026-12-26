#include <cassert>
#include <cstring>

int len(const char (&s)[5]) {
  int n = 0;
  while (s[n] != '\0') {
    ++n;
  }
  return n;
}

int len5(const char *s) {
  int n = 0;
  while (s[n] != '\0') {
    ++n;
  }
  return n;
}

int sum(const int (&a)[3]) { return a[0] + a[1] + a[2]; }

void fill(int (&a)[3], int v) {
  for (int i = 0; i < 3; ++i) {
    a[i] = v;
  }
}

int sum_twice(const int (&a)[3]) { return sum(a) + sum(a); }

int sum_ptr(const int *p) { return p[0] + p[1] + p[2]; }

int sum_decayed(const int (&a)[3]) { return sum_ptr(a); }

void bump_ptr(int *p) { p[0] += 1; }

void bump_decayed(int (&a)[3]) { bump_ptr(a); }

void fill_and_sum(int (&a)[3], int v, int &out) {
  fill(a, v);
  out = sum_twice(a);
}

const char (&pick(const char (&s)[5]))[5] { return s; }

struct Point {
  int x;
  int y;
};

int sum_points(const Point (&p)[2]) {
  return p[0].x + p[0].y + p[1].x + p[1].y;
}

void shift_points(Point (&p)[2], int d) {
  p[0].x += d;
  p[1].y += d;
}

int total_len(const char *(&names)[2]) {
  return len5(names[0]) + len5(names[1]);
}

const int kTable[2][3] = {{1, 2, 3}, {4, 5, 6}};

struct Arrays {
  int t;
  int g[2];
  int m[2][2];
};
int global[2] = {1, 2};
int (&get_global())[2] { return global; }
int (*address(int (&r)[2]))[2] { return &r; }
int sum_pointee(const int (*p)[2]) { return (*p)[0] + (*p)[1]; }

static void test_addresses() {
  int a[2] = {1, 2};
  int (*pa)[2] = address(a);
  assert(pa == &a && (*pa)[1] == 2);
  (*pa)[0] = 5;
  assert(a[0] == 5 && sum_pointee(address(a)) == 7);
  int (*pg)[2] = &get_global();
  (*pg)[1] = 9;
  assert(global[1] == 9 && pg == &global);
  Arrays s = {1, {2, 3}, {{4, 5}, {6, 7}}};
  int (&rg)[2] = s.g;
  int (*pf)[2] = &rg;
  (*pf)[1] = 8;
  assert(s.g[1] == 8 && pf == &s.g);
  int (&row)[2] = s.m[1];
  int (*pr)[2] = &row;
  assert((*pr)[1] == 7 && pr == &s.m[1]);
  --pr;
  assert((*pr)[0] == 4);
  int (&m)[2][2] = s.m;
  int (*pm)[2][2] = &m;
  (*pm)[1][0] = 66;
  assert(s.m[1][0] == 66);
  bool c = a[0] == 5;
  int (&rc)[2] = c ? (rg) : a;
  assert(rc[1] == 8);
  int (*pc)[2] = c ? &rg : &a;
  assert((*pc)[1] == 8);
  int (&rp)[2] = (rg);
  assert((rp)[1] == 8);
}

int main() {
  assert(len("beta") == 4);
  char buf[5] = "abcd";
  assert(len(buf) == 4);
  int arr[3] = {1, 2, 3};
  assert(sum(arr) == 6);
  assert(sum({1, 2, 3}) == 6);
  fill(arr, 7);
  assert(sum(arr) == 21);
  assert(sum_twice(arr) == 42);
  int out = 0;
  fill_and_sum(arr, 2, out);
  assert(out == 12);
  assert(arr[0] == 2);
  const char (&lit)[5] = "beta";
  assert(len(lit) == 4);
  assert(pick("beta")[0] == 'b');
  assert(len(pick(buf)) == 4);
  Point pts[2] = {{1, 2}, {3, 4}};
  assert(sum_points(pts) == 10);
  shift_points(pts, 10);
  assert(pts[0].x == 11);
  assert(pts[1].y == 14);
  assert(sum_points(pts) == 30);
  assert(sum_decayed(arr) == sum(arr));
  bump_decayed(arr);
  assert(arr[0] == 3);

  const char *names[2] = {"ab", "cde"};
  assert(total_len(names) == 5);

  int rows[2][3] = {{1, 2, 3}, {4, 5, 6}};
  int (*p)[3] = rows;
  ++p;
  assert(*p == &rows[1][0]);
  int (&r)[3] = *p;
  assert(r[0] == 4);
  assert(sum(r) == 15);
  assert(sum(*p) == 15);
  int (*q)[3] = rows;
  assert(sum(q[1]) == 15);
  assert(q[1] == &rows[1][0]);
  q[1][2] = 8;
  assert(rows[1][2] == 8 && rows[0][2] == 3);
  rows[0][1] = rows[0][2];
  q[1][0] = q[0][1];
  q[1][1] += q[0][2];
  assert(rows[0][1] == 3 && rows[1][0] == 3 && rows[1][1] == 8);
  assert(&rows[1][2] - &rows[1][0] == 2);

  int key[4] = {0, 4, 5, 6};
  assert(memcmp(&key[1], kTable[1], sizeof(kTable[1])) == 0);
  assert(memcmp(&key[1], kTable[0], sizeof(kTable[0])) != 0);
  assert(kTable[1][2] == 6 && kTable[0][1] == 2);
  test_addresses();
  return 0;
}

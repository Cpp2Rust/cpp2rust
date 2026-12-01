#include <cassert>
#include <vector>

static int assigns = 0;

struct Partial {
  int v;
  int keep;
  Partial(int v, int keep) : v(v), keep(keep) {}
  Partial(const Partial &o) : v(o.v), keep(o.keep) {}
  Partial &operator=(const Partial &o) {
    if (this == &o) {
      return *this;
    }
    v = o.v;
    ++assigns;
    return *this;
  }
};

struct NonConstAssign {
  int mark;
  NonConstAssign() : mark(0) {}
  NonConstAssign &operator=(NonConstAssign &o) {
    mark = o.mark + 1;
    return *this;
  }
  NonConstAssign &operator=(const NonConstAssign &o) {
    mark = o.mark + 10;
    return *this;
  }
};

struct RefQualified {
  int mark;
  RefQualified() : mark(0) {}
  RefQualified &operator=(const RefQualified &o) & {
    mark = o.mark + 1;
    return *this;
  }
};

struct Holder {
  Partial p;
  Partial arr[2];
};

static int copies = 0;

// The copy assignment is implicit, and does not copy construct.
struct CopyCounted {
  int v;
  CopyCounted(int v) : v(v) {}
  CopyCounted(const CopyCounted &o) : v(o.v) { ++copies; }
};

struct HasCopyCounted {
  CopyCounted c;
  CopyCounted arr[2];
};

// The assignment operator of a field called with the member call syntax.
struct ExplicitOperatorCall {
  std::vector<int> w;
  ExplicitOperatorCall &operator=(const ExplicitOperatorCall &o) {
    w.operator=(o.w);
    return *this;
  }
};

int main() {
  Partial a(1, 100), b(2, 200), c(3, 300);
  a = b;
  assert(a.v == 2 && a.keep == 100);
  assert(assigns == 1);

  c = a = b;
  assert(c.v == 2 && c.keep == 300);
  assert(assigns == 3);

  a = a;
  assert(assigns == 3);

  a = Partial(9, 900);
  assert(a.v == 9 && a.keep == 100);
  assert(assigns == 4);

  Partial &ra = a;
  ra = c;
  assert(a.v == 2);
  Partial *pa = &a;
  *pa = b;
  assert(a.v == 2);
  assert(assigns == 6);

  Holder h{Partial(4, 40), {Partial(5, 50), Partial(6, 60)}};
  h.p = b;
  h.arr[1] = c;
  assert(h.p.v == 2 && h.p.keep == 40);
  assert(h.arr[1].v == 2 && h.arr[1].keep == 60);
  assert(assigns == 8);

  NonConstAssign n, n1, n2;
  const NonConstAssign cn;
  n1 = n;
  n2 = cn;
  assert(n1.mark == 1);
  assert(n2.mark == 10);

  RefQualified r, r1;
  r1 = r;
  assert(r1.mark == 1);

  Holder h2{Partial(7, 70), {Partial(8, 80), Partial(9, 90)}};
  h2 = h;
  assert(h2.p.v == 2 && h2.p.keep == 70);
  assert(h2.arr[1].v == 2 && h2.arr[1].keep == 90);
  assert(assigns == 11);

  CopyCounted cc1(1), cc2(2);
  cc1 = cc2;
  assert(cc1.v == 2);
  HasCopyCounted hc1{CopyCounted(1), {CopyCounted(2), CopyCounted(3)}};
  HasCopyCounted hc2{CopyCounted(4), {CopyCounted(5), CopyCounted(6)}};
  hc1 = hc2;
  assert(hc1.c.v == 4 && hc1.arr[0].v == 5 && hc1.arr[1].v == 6);
  assert(copies == 0);
  ExplicitOperatorCall e1, e2;
  e1.w.push_back(5);
  e2 = e1;
  assert(e2.w.size() == 1 && e2.w[0] == 5 && e1.w.size() == 1);
  return 0;
}

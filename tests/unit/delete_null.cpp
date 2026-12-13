#include <cassert>
#include <cstdio>

int dtors = 0;
int sum = 0;
int calls = 0;

struct Counter {
  int x;
  ~Counter() { dtors += 1; }
};

struct Reader {
  int x;
  ~Reader() { sum += x; }
};

struct Wrapper {
  Reader inner;
};

Reader *get_null() {
  calls += 1;
  return nullptr;
}

int main() {
  Counter *c1 = nullptr;
  delete c1;
  Counter *c2 = nullptr;
  delete[] c2;

  Reader *r1 = nullptr;
  delete r1;
  Reader *r2 = nullptr;
  delete[] r2;

  Wrapper *w1 = nullptr;
  delete w1;
  Wrapper *w2 = nullptr;
  delete[] w2;

  delete get_null();
  delete[] get_null();

  assert(dtors == 0);
  assert(sum == 0);
  assert(calls == 2);

  Counter *live_c = new Counter{1};
  delete live_c;
  Reader *live_r = new Reader{10};
  delete live_r;
  Wrapper *live_w = new Wrapper{Reader{7}};
  delete live_w;

  assert(dtors == 1);
  assert(sum == 17);
  printf("dtors=%d sum=%d calls=%d\n", dtors, sum, calls);
  return 0;
}

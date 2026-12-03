#include <cassert>
#include <memory>

struct Data {
  int v;
};

struct Holder {
  std::unique_ptr<Data> data;
  int n;
  void set(Data *p) { data.reset(p); }
};

// The receiver of reset is evaluated before its argument.
static int trace = 0;

Holder *pick_holder(Holder *h) {
  trace = trace * 10 + 1;
  return h;
}

Data *make_data(int v) {
  trace = trace * 10 + 2;
  return new Data{v};
}

int main() {
  Holder h;
  h.n = 1;
  Holder *hp = &h;
  hp->data.reset(new Data{3});
  assert(h.data->v == 3);
  h.set(new Data{4});
  assert(hp->data->v == 4);
  hp->data->v += hp->n;
  assert(h.data->v == 5);
  pick_holder(hp)->data.reset(make_data(6));
  assert(trace == 12 && h.data->v == 6);
  return 0;
}

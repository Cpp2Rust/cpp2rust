#include <cassert>
#include <vector>

struct Node {
  int value = 0;
  std::vector<Node> children;
};

struct Odd;

struct Even {
  std::vector<Odd> next;
};

struct Odd {
  int copies = 0;
  std::vector<Even> next;
  Odd() {}
  Odd(const Odd &o) : copies(o.copies + 1), next(o.next) {}
};

static int sum(const Node &node) {
  int result = node.value;
  for (const Node &child : node.children) {
    result += sum(child);
  }
  return result;
}

static void recursive_types() {
  Node child;
  child.value = 2;
  child.children.push_back(Node());
  child.children[0].value = 5;
  Node root;
  root.children.push_back(child);
  root.children.push_back(child);
  Node copy = root;
  copy.children[1].children[0].value = 10;
  assert(sum(root) == 14 && sum(copy) == 19);

  Even even;
  even.next.push_back(Odd());
  assert(even.next[0].copies == 1);
  Even other = even;
  assert(other.next[0].copies == 2 && even.next[0].copies == 1);
}

int main() {
  std::vector<std::vector<int>> v1;
  std::vector<int> v2 = {1};
  v1.push_back(v2);

  assert(v1.back().at(0) == 1);

  recursive_types();
  return 0;
}

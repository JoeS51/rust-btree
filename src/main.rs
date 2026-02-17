use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Node {
    child: RefCell<Vec<Rc<Node>>>,
    value: i32,
}

impl Node {
    fn new(value: i32) -> Rc<Node> {
        Rc::new(Node {
            child: RefCell::new(Vec::new()),
            value,
        })
    }

    fn add_children(parent: &Rc<Node>, child: Rc<Node>) {
        parent.child.borrow_mut().push(child);
    }
}

fn main() {
    let root = Node::new(3);
    let child1 = Node::new(1);
    let child2 = Node::new(2);
    Node::add_children(&root, child1);
    Node::add_children(&root, child2);

    println!("{root:#?}");
}

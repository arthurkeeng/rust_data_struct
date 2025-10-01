
use std::rc::Rc;
use std::cell::RefCell;

#[derive(Debug)]
struct Node {
    value : i32 , 
    children : Vec<Rc<RefCell<Node>>>
}

impl Node {
    fn new(value : i32) -> Rc<RefCell<Node>>{
        Rc::new(RefCell::new(Node{
            value ,
            children : Vec::new()
            
        }))
    }

    fn add_child(parent : &Rc<RefCell<Node>> , 
        child : Rc<RefCell<Node>>
    ){
        parent.borrow_mut().children.push(child)
    }
}

fn dfs(node : Rc<RefCell<Node>>){
    println!("{}" , node.borrow().value);

    for child in node.borrow().children.iter(){
        dfs(child.clone())
    }
}

fn main(){
    let root = Node::new(1);
let child2 = Node::new(2);
let child3 = Node::new(3);
let child4 = Node::new(4);
let child5 = Node::new(5);
let child6 = Node::new(6);

Node::add_child(&root, child2.clone());
Node::add_child(&root, child3.clone());
Node::add_child(&child3, child4.clone());
Node::add_child(&child3, child5.clone());
Node::add_child(&child4, child6.clone());


dfs(root)
}
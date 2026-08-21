use std::sync::{Arc, RwLock, Weak};

pub type LinkedListNodeRef<T> = Arc<RwLock<LinkedListNode<T>>>;
pub type LinkedListNodeWeakRef<T> = Weak<RwLock<LinkedListNode<T>>>;

pub struct LinkedListNode<T> {
    value: T,
    prev: Option<LinkedListNodeWeakRef<T>>,
    next: Option<LinkedListNodeRef<T>>,
    in_list: bool,
}

impl<T> LinkedListNode<T> {
    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn value_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

#[derive(Default)]
pub struct LinkedList<T> {
    head: Option<LinkedListNodeRef<T>>,
    tail: Option<LinkedListNodeRef<T>>,
    len: usize,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        Self {
            head: None,
            tail: None,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn push_front(&mut self, value: T) -> LinkedListNodeRef<T> {
        let node = Arc::new(RwLock::new(LinkedListNode {
            value,
            prev: None,
            next: self.head.clone(),
            in_list: true,
        }));

        match self.head.take() {
            Some(old_head) => {
                old_head.write().unwrap().prev = Some(Arc::downgrade(&node));
                self.head = Some(node.clone());
            }
            None => {
                self.tail = Some(node.clone());
                self.head = Some(node.clone());
            }
        }

        self.len += 1;
        node
    }

    pub fn push_back(&mut self, value: T) -> LinkedListNodeRef<T> {
        let node = Arc::new(RwLock::new(LinkedListNode {
            value,
            prev: self.tail.as_ref().map(Arc::downgrade),
            next: None,
            in_list: true,
        }));

        match self.tail.take() {
            Some(old_tail) => {
                old_tail.write().unwrap().next = Some(node.clone());
                self.tail = Some(node.clone());
            }
            None => {
                self.head = Some(node.clone());
                self.tail = Some(node.clone());
            }
        }

        self.len += 1;
        node
    }

    pub fn pop_front(&mut self) -> Option<T> {
        let node = self.head.take()?;
        let next = node.write().unwrap().next.take();

        match next {
            Some(next) => {
                next.write().unwrap().prev = None;
                self.head = Some(next);
            }
            None => self.tail = None,
        }

        self.len -= 1;
        Arc::try_unwrap(node)
            .ok()
            .map(|cell| cell.into_inner().unwrap().value)
    }

    pub fn pop_back(&mut self) -> Option<T> {
        let node = self.tail.take()?;
        let prev = node.write().unwrap().prev.take().and_then(|w| w.upgrade());

        match prev {
            Some(prev) => {
                prev.write().unwrap().next = None;
                self.tail = Some(prev);
            }
            None => self.head = None,
        }

        self.len -= 1;
        Arc::try_unwrap(node)
            .ok()
            .map(|cell| cell.into_inner().unwrap().value)
    }

    pub fn front(&self) -> Option<LinkedListNodeRef<T>> {
        self.head.clone()
    }

    pub fn back(&self) -> Option<LinkedListNodeRef<T>> {
        self.tail.clone()
    }

    pub fn contains(&self, node: &LinkedListNodeRef<T>) -> bool {
        let Some(head) = &self.head else { return false };
        let mut current = Some(head.clone());

        while let Some(current_node) = current {
            if Arc::ptr_eq(&current_node, node) {
                return true;
            }
            current = current_node.read().unwrap().next.clone();
        }

        false
    }

    pub fn insert_node(&mut self, node: LinkedListNodeRef<T>) {
        {
            let mut node_ref = node.write().unwrap();
            debug_assert!(!node_ref.in_list);
            node_ref.prev = self.tail.as_ref().map(Arc::downgrade);
            node_ref.next = None;
            node_ref.in_list = true;
        }

        match self.tail.take() {
            Some(tail) => {
                tail.write().unwrap().next = Some(node.clone());
                self.tail = Some(node);
            }
            None => {
                self.head = Some(node.clone());
                self.tail = Some(node);
            }
        }

        self.len += 1;
    }

    pub fn remove_node(&mut self, node: LinkedListNodeRef<T>) -> Option<LinkedListNodeRef<T>> {
        if !node.read().unwrap().in_list {
            return None;
        }

        let (prev, next) = {
            let mut node_ref = node.write().unwrap();
            let prev = node_ref.prev.take().and_then(|w| w.upgrade());
            let next = node_ref.next.take();
            (prev, next)
        };

        match &prev {
            Some(prev) => prev.write().unwrap().next = next.clone(),
            None => self.head = next.clone(),
        }

        match &next {
            Some(next) => next.write().unwrap().prev = prev.as_ref().map(Arc::downgrade),
            None => self.tail = prev.clone(),
        }

        node.write().unwrap().in_list = false;
        self.len -= 1;

        Some(node.clone())
    }

    pub fn iter_nodes(&self) -> impl Iterator<Item = LinkedListNodeRef<T>> {
        let mut current = self.head.clone();
        std::iter::from_fn(move || {
            let node = current.take()?;
            current = node.read().unwrap().next.clone();
            Some(node)
        })
    }
}

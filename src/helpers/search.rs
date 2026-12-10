use num_traits::Zero;
use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
    fmt::Debug,
    hash::Hash,
    ops::Add,
    sync::Arc,
};

pub trait GraphWeight: Copy + Ord + Add<Output = Self> + Debug + Zero {}
impl<T: Copy + Ord + Add<Output = Self> + Debug + Zero> GraphWeight for T {}

pub trait GraphNode: Eq + Hash + Clone + Debug {
    const USE_UPGRADE: bool = false;
    fn is_strict_upgrade(&self, _other: &Self) -> bool {
        false
    }
}
impl GraphNode for Arc<str> {}
impl<T: GraphNode> GraphNode for &T {
    const USE_UPGRADE: bool = T::USE_UPGRADE;
    fn is_strict_upgrade(&self, other: &Self) -> bool {
        (*self).is_strict_upgrade(other)
    }
}

pub struct Graph<Node: GraphNode, Weight: GraphWeight> {
    entries: HashMap<Node, HashMap<Node, Weight>>,
}

impl<Node: GraphNode, Weight: GraphWeight> Graph<Node, Weight> {
    pub fn new_directed(edges: impl IntoIterator<Item = (Node, Node, Weight)>) -> Self {
        let mut graph = Self {
            entries: HashMap::new(),
        };
        for (start, end, weight) in edges {
            graph.connect(start, end, weight)
        }
        graph
    }

    pub fn new_undirected(edges: impl IntoIterator<Item = (Node, Node, Weight)>) -> Self {
        let mut graph = Self {
            entries: HashMap::new(),
        };
        for (start, end, weight) in edges {
            graph.connect(start.clone(), end.clone(), weight);
            graph.connect(end, start, weight);
        }
        graph
    }

    pub fn connect(&mut self, start: Node, end: Node, weight: Weight) {
        let conns = self.entries.entry(start).or_default();
        let conn = conns.entry(end).or_insert(weight);
        if *conn > weight {
            *conn = weight
        }
    }

    pub fn neighbours<'a>(&'a self, node: &'a Node) -> Vec<(&'a Node, Weight)> {
        if let Some(map) = self.entries.get(node) {
            map.iter().map(|(n, w)| (n, *w)).collect()
        } else {
            vec![]
        }
    }

    pub fn dijkstra<'a>(
        &'a self,
        start: &'a Node,
        end: &'a Node,
    ) -> Option<(Vec<&'a Node>, Weight)> {
        dijkstra(|n| self.neighbours(n), start, end)
    }

    pub fn a_star<'a>(
        &'a self,
        start: &'a Node,
        end: &'a Node,
        heuristic: impl Fn(&'a Node) -> Weight,
    ) -> Option<(Vec<&'a Node>, Weight)> {
        a_star(|n| self.neighbours(n), start, end, |n| (heuristic)(*n))
    }

    pub fn floodfill<'a>(&'a self, start: &'a Node) -> HashMap<&'a Node, Weight> {
        floodfill(|n| self.neighbours(n), start)
    }

    pub fn floodstra<'a>(
        &'a self,
        end: &'a Node,
    ) -> HashMap<&'a Node, (Option<&'a Node>, Weight)> {
        floodstra(|n| self.neighbours(n), end)
    }
}

struct SearchRequest<Node: GraphNode, Weight: GraphWeight>(Node, Weight, Weight);

impl<Node: GraphNode, Weight: GraphWeight> PartialEq for SearchRequest<Node, Weight> {
    fn eq(&self, other: &Self) -> bool {
        self.1 + self.2 == other.1 + other.2
    }
}
impl<Node: GraphNode, Weight: GraphWeight> PartialOrd for SearchRequest<Node, Weight> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<Node: GraphNode, Weight: GraphWeight> Eq for SearchRequest<Node, Weight> {}

impl<Node: GraphNode, Weight: GraphWeight> Ord for SearchRequest<Node, Weight> {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.1 + self.2).cmp(&(other.1 + other.2)).reverse()
    }
}

pub trait EndCondition<Node: GraphNode> {
    fn is_end(&self, node: &Node) -> bool;
}

impl<T: GraphNode> EndCondition<T> for T {
    fn is_end(&self, node: &T) -> bool {
        self == node
    }
}

impl<T: GraphNode> EndCondition<T> for &dyn Fn(&T) -> bool {
    fn is_end(&self, node: &T) -> bool {
        (self)(node)
    }
}

pub fn dijkstra<Node: GraphNode, Weight: GraphWeight>(
    neighbours: impl Fn(Node) -> Vec<(Node, Weight)>,
    start: Node,
    end: impl EndCondition<Node>,
) -> Option<(Vec<Node>, Weight)> {
    a_star(neighbours, start, end, |_| Weight::zero())
}

pub fn a_star<Node: GraphNode, Weight: GraphWeight>(
    neighbours: impl Fn(Node) -> Vec<(Node, Weight)>,
    start: Node,
    end: impl EndCondition<Node>,
    heuristic: impl Fn(&Node) -> Weight,
) -> Option<(Vec<Node>, Weight)> {
    if Node::USE_UPGRADE {
        println!("WARN: using inefficient USE_UPGRADE search augmentation");
    }
    let mut seen: HashMap<Node, (Option<Node>, Weight, Weight)> =
        HashMap::from_iter([(start.clone(), (None, Weight::zero(), (heuristic)(&start)))]);
    let mut neighbour_cache = HashMap::new();
    let heur = (heuristic)(&start);
    let mut search_heap = BinaryHeap::from_iter([SearchRequest(start, Weight::zero(), heur)]);
    // let mut furthest = Weight::zero();
    while let Some(SearchRequest(node, weight, _)) = search_heap.pop() {
        //println!("Searching {node:?}, {weight:?}");
        let n = (neighbours)(node.clone());
        neighbour_cache.insert(node.clone(), n.clone());
        // if furthest < weight {
        //     println!("New furthest distance: {weight:?}, heap {}", search_heap.len());
        //     furthest = weight;
        // }
        'neighbour: for (neighbour, dist) in n {
            let new_dist = weight + dist;
            let new_heur = (heuristic)(&neighbour);
            if Node::USE_UPGRADE {
                for (node, (_, old_dist, _)) in &seen {
                    if node.is_strict_upgrade(&neighbour) && *old_dist <= dist {
                        // println!("Skipping {neighbour:?} / {dist:?} in favour of {node:?} / {old_dist:?}");
                        continue 'neighbour;
                    }
                }
            }
            //println!("Neighbour -- {neighbour:?} with dist {new_dist:?}");
            let (seen_prec, seen_dist, _) = if let Some(entry) = seen.get_mut(&neighbour) {
                if entry.1 <= new_dist {
                    //println!("Skipping, previous score {:?} was better", entry.1);
                    continue;
                }
                //println!("Overwriting previous entry {entry:?}");
                entry
            } else {
                seen.entry(neighbour.clone())
                    .or_insert((None, Weight::zero(), new_heur))
            };
            *seen_prec = Some(node.clone());
            *seen_dist = new_dist;
            search_heap.push(SearchRequest(neighbour.clone(), new_dist, new_heur));

            if end.is_end(&neighbour) {
                let mut path = vec![];
                let mut last = neighbour;
                while let Some((Some(prec), _, _)) = seen.get(&last) {
                    path.push(last);
                    last = prec.clone();
                }
                path.reverse();
                return Some((path, new_dist));
            }
        }
    }
    None
}

pub fn floodstra<Node: GraphNode, Weight: GraphWeight>(
    neighbours: impl Fn(Node) -> Vec<(Node, Weight)>,
    end: Node,
) -> HashMap<Node, (Option<Node>, Weight)> {
    if Node::USE_UPGRADE {
        println!("WARN: using inefficient USE_UPGRADE search augmentation");
    }
    let mut seen: HashMap<Node, (Option<Node>, Weight)> =
        HashMap::from_iter([(end.clone(), (None, Weight::zero()))]);
    let mut neighbour_cache = HashMap::new();
    let mut search_heap =
        BinaryHeap::from_iter([SearchRequest(end, Weight::zero(), Weight::zero())]);
    // let mut furthest = Weight::zero();
    while let Some(SearchRequest(node, weight, _)) = search_heap.pop() {
        //println!("Searching {node:?}, {weight:?}");
        let n = (neighbours)(node.clone());
        neighbour_cache.insert(node.clone(), n.clone());
        // if furthest < weight {
        //     println!("New furthest distance: {weight:?}, heap {}", search_heap.len());
        //     furthest = weight;
        // }
        'neighbour: for (neighbour, dist) in n {
            let new_dist = weight + dist;
            if Node::USE_UPGRADE {
                for (node, (_, old_dist)) in &seen {
                    if node.is_strict_upgrade(&neighbour) && *old_dist <= dist {
                        // println!("Skipping {neighbour:?} / {dist:?} in favour of {node:?} / {old_dist:?}");
                        continue 'neighbour;
                    }
                }
            }
            //println!("Neighbour -- {neighbour:?} with dist {new_dist:?}");
            let (seen_prec, seen_dist) = if let Some(entry) = seen.get_mut(&neighbour) {
                if entry.1 <= new_dist {
                    //println!("Skipping, previous score {:?} was better", entry.1);
                    continue;
                }
                //println!("Overwriting previous entry {entry:?}");
                entry
            } else {
                seen.entry(neighbour.clone())
                    .or_insert((None, Weight::zero()))
            };
            *seen_prec = Some(node.clone());
            *seen_dist = new_dist;
            search_heap.push(SearchRequest(neighbour.clone(), new_dist, Weight::zero()));
        }
    }
    seen
}

pub fn floodfill<Node: GraphNode, Weight: GraphWeight>(
    neighbours: impl Fn(Node) -> Vec<(Node, Weight)>,
    start: Node,
) -> HashMap<Node, Weight> {
    let mut seen: HashMap<Node, Weight> = HashMap::from_iter([(start.clone(), Weight::zero())]);
    let mut neighbour_cache = HashMap::new();
    let mut search_heap =
        BinaryHeap::from_iter([SearchRequest(start, Weight::zero(), Weight::zero())]);
    while let Some(SearchRequest(node, weight, _)) = search_heap.pop() {
        //println!("Searching {node:?}, {weight:?}");
        let n = (neighbours)(node.clone());
        neighbour_cache.insert(node.clone(), n.clone());
        for (neighbour, dist) in n {
            let new_dist = weight + dist;
            //println!("Neighbour -- {neighbour:?} with dist {new_dist:?}");
            if let Some(entry) = seen.get_mut(&neighbour) {
                if *entry <= new_dist {
                    //println!("Skipping, previous score {:?} was better", entry.1);
                    continue;
                }
                //println!("Overwriting previous entry {entry:?}");
                *entry = new_dist;
            } else {
                seen.insert(neighbour.clone(), new_dist);
            }
            search_heap.push(SearchRequest(neighbour.clone(), new_dist, Weight::zero()));
        }
    }
    seen
}

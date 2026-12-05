mod disjoint_sets;

use disjoint_sets::DisjointSets;

fn test_disjoint_sets() {
    let mut djs = DisjointSets::new(5);

    djs.display();

    djs.union(0, 2);
    djs.display();

    djs.union(4, 2);
    djs.display();

    djs.union(3, 1);
    djs.display();

    djs.union(3, 4);
    djs.display();

    let rep = djs.find(3);
    djs.display();

    println!("DisjointSetsFind(djs, 3): {}", rep);
}

fn main() {
    print!("\n########################### TestDisjointSets() ######################\n\n\n");

    test_disjoint_sets();
}

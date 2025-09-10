use deepmerge_derive::DeepMerge;

#[derive(DeepMerge)]
#[merge(policy(sequence = "invalid_policy"))]
struct BadSequencePolicy {
    items: Vec<String>,
}

fn main() {}

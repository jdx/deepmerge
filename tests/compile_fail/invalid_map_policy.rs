use deepmerge::DeepMerge;

#[derive(DeepMerge)]
#[merge(policy(map = "invalid_map_policy"))]
struct BadMapPolicy {
    data: std::collections::HashMap<String, i32>,
}

fn main() {}
use triton_constraint_builder::Constraints;

fn main() {
    let mut c = Constraints::all();
    let n = [c.init.len(), c.cons.len(), c.tran.len(), c.term.len()];
    let s = c.lower_to_target_degree_through_substitutions(Constraints::default_degree_lowering_info());
    let main = s.main.init.len() + s.main.cons.len() + s.main.tran.len() + s.main.term.len();
    let aux = s.aux.init.len() + s.aux.cons.len() + s.aux.tran.len() + s.aux.term.len();
    let c = c.combine_with_substitution_induced_constraints(s);
    let total = c.init.len() + c.cons.len() + c.tran.len() + c.term.len();
    println!(
        "set={:<40} constraints_before={} lowering_main={main} lowering_aux={aux} constraints_after={total}",
        std::env::var("I14_SET").unwrap_or("<all>".into()),
        n.iter().sum::<usize>()
    );
}

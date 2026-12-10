use crate::grammar::{Glc, Production, ProductionWithLambda, Symbol, Variable};
use std::collections::{HashMap, HashSet};

// ============== Simplification ==============

pub fn simplify(glc: Glc<ProductionWithLambda>) -> Glc<Production> {
    println!("{glc}");
    println!("==================");

    let glc = eliminate_lambda_productions(glc).unwrap();
    println!("{glc}");
    println!("==================");

    let glc = eliminate_unit_derivations(glc);
    println!("{glc}");
    println!("==================");

    let glc = remove_useless_productions(glc);
    println!("{glc}");
    println!("==================");

    glc
}

// ============== Lambda elimination ==============

fn eliminate_lambda_productions(
    mut glc: Glc<ProductionWithLambda>,
) -> Result<Glc<Production>, anyhow::Error> {
    let lambda_variables = lambda_variables(&glc);

    for lambda_variable in lambda_variables {
        for productions in glc.rules.values_mut() {
            *productions = productions
                .iter()
                .filter(|&prod| *prod != ProductionWithLambda::Lambda)
                .flat_map(|p| generate_variants(p, lambda_variable))
                .collect();

            productions.sort();
            productions.dedup();
        }
    }

    let glc: Glc<Production> = glc.try_into()?;

    Ok(glc)
}

fn lambda_variables(glc: &Glc<ProductionWithLambda>) -> HashSet<Variable> {
    let mut nullable = HashSet::new();

    for (&var, prods) in &glc.rules {
        if prods.contains(&ProductionWithLambda::Lambda) {
            nullable.insert(var);
        }
    }

    nullable
}

fn generate_variants(
    production: &ProductionWithLambda,
    variable: Variable,
) -> Vec<ProductionWithLambda> {
    let ProductionWithLambda::Production(symbols) = production else {
        return Vec::new();
    };

    let mut removal_positions = Vec::new();

    for (index, symbol) in symbols.iter().enumerate() {
        if *symbol == Symbol::Var(variable) {
            removal_positions.push(index);
        }
    }

    let mut current = Vec::new();
    let combinations = build_combinations(symbols, &mut current, &removal_positions, 0);

    let mut variants = Vec::new();

    for variant in combinations.into_iter().filter(|p| !p.is_empty()) {
        variants.push(ProductionWithLambda::Production(variant));
    }

    variants
}

fn build_combinations(
    symbols: &[Symbol],
    current: &mut Vec<Symbol>,
    removal_positions: &[usize],
    index: usize,
) -> HashSet<Vec<Symbol>> {
    let mut combinations = HashSet::new();

    if symbols.len() == index {
        combinations.insert(current.clone());
        return combinations;
    }

    if removal_positions.contains(&index) {
        combinations.extend(build_combinations(
            symbols,
            current,
            removal_positions,
            index + 1,
        ));
    }

    current.push(symbols[index]);
    combinations.extend(build_combinations(
        symbols,
        current,
        removal_positions,
        index + 1,
    ));
    current.pop();

    combinations
}

// ============== Remove unit derivations ==============

fn eliminate_unit_derivations(mut glc: Glc<Production>) -> Glc<Production> {
    let derivations = unit_productions(&glc);

    let mut rules = HashMap::new();

    for variable in glc.rules.keys() {
        let mut unit_set = HashSet::new();
        dfs(*variable, &derivations, &mut unit_set);
        let mut new_prods = Vec::new();
        for target in unit_set {
            if let Some(target_prods) = glc.rules.get(&target) {
                for p in target_prods {
                    let is_unit = p.len() == 1 && matches!(p[0], Symbol::Var(_));
                    if !is_unit && !new_prods.contains(p) {
                        new_prods.push(p.clone());
                    }
                }
            }
        }

        rules.insert(*variable, new_prods);
    }

    glc.rules = rules;

    glc
}

fn unit_productions(glc: &Glc<Production>) -> HashMap<Variable, Vec<Variable>> {
    let mut acc_unit_derivations = HashMap::new();

    for (key, production) in glc.rules.iter() {
        for p in production {
            if p.len() == 1
                && let Symbol::Var(v) = p[0]
            {
                let direct_reaches = acc_unit_derivations.entry(*key).or_insert(Vec::new());

                direct_reaches.push(v);
            }
        }
    }

    acc_unit_derivations
}

fn dfs(
    current: Variable,
    direct_map: &HashMap<Variable, Vec<Variable>>,
    visited: &mut HashSet<Variable>,
) {
    if !visited.insert(current) {
        return;
    }

    if let Some(neighbors) = direct_map.get(&current) {
        for &next in neighbors {
            dfs(next, direct_map, visited);
        }
    }
}

// ============== Remove useless productions ==============

fn generator_variables(glc: &Glc<Production>) -> HashSet<&Variable> {
    let mut geradoras = HashSet::new();
    let mut prev_size = 1;
    let mut curr = 0;

    geradoras.insert(&glc.initial);

    while prev_size != curr {
        prev_size = curr;
        for (var, prods) in glc.rules.iter() {
            for symbols in prods {
                let all_gen = symbols.iter().all(|s| match s {
                    Symbol::Letter(_) => true,
                    Symbol::Var(v) => geradoras.contains(v),
                });

                if all_gen {
                    geradoras.insert(var);
                }
            }
        }
        curr = geradoras.len();
    }

    geradoras
}

fn remove_useless_productions(mut glc: Glc<Production>) -> Glc<Production> {
    let geradoras = generator_variables(&glc);

    let mut rules = HashMap::new();
    let mut variables = Vec::new();
    for gerador in glc.variables.iter() {
        if geradoras.contains(gerador) {
            let valid_prods = glc.rules[gerador]
                .iter()
                .filter(|p| {
                    p.iter().all(|s| match s {
                        Symbol::Letter(_) => true,
                        Symbol::Var(v) => geradoras.contains(v),
                    })
                })
                .cloned()
                .collect();

            rules.insert(*gerador, valid_prods);
            variables.push(*gerador);
        }
    }

    glc.rules = rules;
    glc.variables = variables;

    let mut adj: HashMap<Variable, Vec<Variable>> = HashMap::new();

    for (&var, prods) in &glc.rules {
        for p in prods {
            for sym in p {
                if let Symbol::Var(target) = sym {
                    adj.entry(var).or_default().push(*target);
                }
            }
        }
    }

    let mut alcancaveis = HashSet::new();
    dfs(glc.initial, &adj, &mut alcancaveis);

    let mut rules = HashMap::new();

    for alcancavel in alcancaveis {
        rules.insert(alcancavel, glc.rules.get(&alcancavel).unwrap().clone());
    }

    glc.rules = rules;

    glc
}

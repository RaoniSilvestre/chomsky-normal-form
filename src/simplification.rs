use crate::{
    grammar::{Glc, Production, ProductionWithLambda, Symbol, Variable},
    logger::log,
};
use std::collections::{HashMap, HashSet};

// ============== Simplification ==============

pub fn simplify(glc: Glc<ProductionWithLambda>) -> Glc<Production> {
    log!("Entrada", &glc);

    let glc = eliminate_lambda_productions(glc);
    log!("Após eliminação de produções vazias", &glc);

    let glc = eliminate_unit_derivations(glc);
    log!("Após eliminação de produções unitárias", &glc);

    let glc = remove_useless_productions(glc);
    log!("Após remoção de símbolos inúteis", &glc);

    let glc = normalize(glc);
    log!("Após normalização", &glc);

    glc
}

// ============== Normalization ==============
//
// Ordena e remove produções duplicadas de cada regra.
fn normalize(mut glc: Glc<Production>) -> Glc<Production> {
    for productions in glc.rules.values_mut() {
        productions.sort();
        productions.dedup();
    }

    glc
}

// ============== Lambda elimination ==============

fn eliminate_lambda_productions(mut glc: Glc<ProductionWithLambda>) -> Glc<Production> {
    let mut nullable = nullable_variables(&glc);
    let generates_lambda = nullable.contains(&glc.initial);
    let initial_on_rhs = glc
        .rules
        .values()
        .flatten()
        .any(|production| match production {
            ProductionWithLambda::Production(symbols) => {
                symbols.contains(&Symbol::Var(glc.initial))
            }
            ProductionWithLambda::Lambda => false,
        });

    if generates_lambda && initial_on_rhs {
        let new_initial = fresh_initial(&glc);

        glc.variables.push(new_initial);
        glc.rules.insert(
            new_initial,
            vec![
                ProductionWithLambda::Production(vec![Symbol::Var(glc.initial)]),
                ProductionWithLambda::Lambda,
            ],
        );
        glc.initial = new_initial;
        nullable.insert(new_initial);
    }

    for variable in nullable {
        for productions in glc.rules.values_mut() {
            *productions = productions
                .iter()
                .filter(|&prod| *prod != ProductionWithLambda::Lambda)
                .flat_map(|p| generate_variants(p, variable))
                .collect();

            productions.sort();
            productions.dedup();
        }
    }

    let rules = glc
        .rules
        .into_iter()
        .map(|(variable, productions)| {
            let productions = productions
                .into_iter()
                .filter_map(|production| match production {
                    ProductionWithLambda::Production(symbols) => Some(symbols),
                    ProductionWithLambda::Lambda => None,
                })
                .collect();

            (variable, productions)
        })
        .collect();

    Glc {
        initial: glc.initial,
        variables: glc.variables,
        alphabeth: glc.alphabeth,
        rules,
        generates_lambda,
    }
}

fn nullable_variables(glc: &Glc<ProductionWithLambda>) -> HashSet<Variable> {
    let mut nullable = HashSet::new();

    loop {
        let mut changed = false;

        for (&variable, productions) in &glc.rules {
            if nullable.contains(&variable) {
                continue;
            }

            let is_nullable = productions.iter().any(|production| match production {
                ProductionWithLambda::Lambda => true,
                ProductionWithLambda::Production(symbols) => {
                    symbols.iter().all(|symbol| match symbol {
                        Symbol::Var(v) => nullable.contains(v),
                        Symbol::Letter(_) => false,
                    })
                }
            });

            if is_nullable {
                nullable.insert(variable);
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    nullable
}

fn fresh_initial(glc: &Glc<ProductionWithLambda>) -> Variable {
    let mut index = 1;

    loop {
        let candidate = Variable::new('S', index);

        if !glc.variables.contains(&candidate) && !glc.rules.contains_key(&candidate) {
            return candidate;
        }

        index += 1;
    }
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

fn generator_variables(glc: &Glc<Production>) -> HashSet<Variable> {
    let mut geradoras = HashSet::new();

    if glc.generates_lambda {
        geradoras.insert(glc.initial);
    }

    loop {
        let mut changed = false;

        for (&variable, productions) in &glc.rules {
            if geradoras.contains(&variable) {
                continue;
            }

            if productions.iter().any(|symbols| {
                symbols.iter().all(|symbol| match symbol {
                    Symbol::Letter(_) => true,
                    Symbol::Var(v) => geradoras.contains(v),
                })
            }) {
                geradoras.insert(variable);
                changed = true;
            }
        }

        if !changed {
            break;
        }
    }

    geradoras
}

fn remove_useless_productions(mut glc: Glc<Production>) -> Glc<Production> {
    let geradoras = generator_variables(&glc);

    if !geradoras.contains(&glc.initial) {
        glc.rules.clear();

        return glc;
    }

    let mut rules = HashMap::new();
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
        }
    }

    glc.rules = rules;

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

    let mut variables: Vec<Variable> = glc.rules.keys().copied().collect();
    variables.sort();
    glc.variables = variables;

    glc
}

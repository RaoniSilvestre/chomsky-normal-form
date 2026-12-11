use crate::{
    grammar::{Glc, Letter, Production, Symbol, Variable},
    logger::log,
};
use std::{collections::HashMap, vec};

pub fn chomsky(mut glc: Glc<Production>) -> Glc<Production> {
    let mut new_rules: HashMap<Variable, Vec<Production>> = HashMap::new();
    let mut idx = 0;

    for (variable, productions) in &glc.rules {
        for production in productions {
            if is_single_terminal(production) {
                let new_prods = new_rules.entry(*variable).or_default();
                new_prods.push(production.clone());
                continue;
            }

            let (new_variables, new_symbols) = update_terminals(production, &mut idx);

            new_rules.entry(*variable).or_default().push(new_symbols);

            for (new_var, letter) in new_variables {
                new_rules.insert(new_var, vec![vec![Symbol::Letter(letter)]]);
            }
        }
    }

    log!(
        "Após substituição de terminais",
        &snapshot(&glc, &new_rules)
    );

    for (variable, productions) in std::mem::take(&mut new_rules) {
        for mut production in productions {
            if is_only_variables(&production) && production.len() > 2 {
                split_productions(&mut production, &mut new_rules, &mut idx);
            }

            new_rules.entry(variable).or_default().push(production);
        }
    }

    log!(
        "Após quebra em produções binárias",
        &snapshot(&glc, &new_rules)
    );

    if glc.generates_lambda {
        new_rules.entry(glc.initial).or_default();
    }

    remove_duplicate_variables(&mut new_rules, &mut glc.initial);

    log!(
        "Após deduplicação de variáveis",
        &snapshot(&glc, &new_rules)
    );

    glc.rules = new_rules;

    if glc.rules.is_empty() {
        glc.variables = vec![glc.initial];
    } else {
        glc.variables = glc.rules.keys().cloned().collect();
        glc.variables.sort();
    }

    log!("Saída final", &glc);

    glc
}

fn snapshot(glc: &Glc<Production>, rules: &HashMap<Variable, Vec<Production>>) -> Glc<Production> {
    Glc {
        initial: glc.initial,
        variables: glc.variables.clone(),
        alphabeth: glc.alphabeth.clone(),
        rules: rules.clone(),
        generates_lambda: glc.generates_lambda,
    }
}

fn split_productions(
    production: &mut Production,
    rules: &mut HashMap<Variable, Vec<Production>>,
    idx: &mut usize,
) {
    while production.len() > 2 {
        let rhs = production.pop().unwrap();
        let lhs = production.pop().unwrap();

        let new_prod = vec![lhs, rhs];

        *idx += 1;
        rules.insert(Variable::new('X', *idx), vec![new_prod]);

        production.push(Symbol::Var(Variable::new('X', *idx)));
    }
}

fn is_single_terminal(production: &[Symbol]) -> bool {
    production.len() == 1 && matches!(production[0], Symbol::Letter(_))
}

fn is_only_variables(production: &[Symbol]) -> bool {
    production.iter().all(|i| matches!(i, Symbol::Var(_)))
}

fn update_terminals(
    production: &[Symbol],
    idx: &mut usize,
) -> (Vec<(Variable, Letter)>, Vec<Symbol>) {
    let mut new_variables = Vec::new();
    let mut new_symbols = Vec::new();

    for symbol in production {
        let new_symbol = match symbol {
            Symbol::Letter(l) => {
                *idx += 1;
                let new_variable = Variable::new('X', *idx);
                let new_symbol = Symbol::Var(new_variable);

                new_variables.push((new_variable, *l));

                new_symbol
            }
            Symbol::Var(v) => Symbol::Var(*v),
        };

        new_symbols.push(new_symbol);
    }

    (new_variables, new_symbols)
}

// This is not actually needed to have a FNC CFG, but its cool to dedup stuff.
//
// Because of this, I didnot worry about actually implementing this and asked an AI for this.
fn remove_duplicate_variables(
    rules: &mut HashMap<Variable, Vec<Production>>,
    initial: &mut Variable,
) {
    loop {
        let mut seen: HashMap<Vec<Production>, Variable> = HashMap::new();
        let mut alias: HashMap<Variable, Variable> = HashMap::new();

        let mut variables: Vec<Variable> = rules.keys().copied().collect();
        variables.sort();
        if let Some(pos) = variables.iter().position(|v| v == initial) {
            let init = variables.remove(pos);
            variables.insert(0, init);
        }

        for variable in variables {
            if variable == *initial {
                continue;
            }

            let mut key = rules[&variable].clone();
            key.sort();
            key.dedup();

            if let Some(&keeper) = seen.get(&key) {
                alias.insert(variable, keeper);
            } else {
                seen.insert(key, variable);
            }
        }

        if alias.is_empty() {
            break;
        }

        let mut new_rules: HashMap<Variable, Vec<Production>> = HashMap::new();

        for (variable, productions) in rules.drain() {
            let keeper = *alias.get(&variable).unwrap_or(&variable);
            let entry = new_rules.entry(keeper).or_default();

            for production in productions {
                let production = production
                    .into_iter()
                    .map(|symbol| match symbol {
                        Symbol::Var(v) => Symbol::Var(*alias.get(&v).unwrap_or(&v)),
                        Symbol::Letter(l) => Symbol::Letter(l),
                    })
                    .collect();

                entry.push(production);
            }
        }

        for productions in new_rules.values_mut() {
            productions.sort();
            productions.dedup();
        }

        *initial = *alias.get(initial).unwrap_or(initial);
        *rules = new_rules;
    }
}

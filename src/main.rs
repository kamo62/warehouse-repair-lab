use std::collections::{BTreeMap, BTreeSet};
use std::{env, fs, process::ExitCode};

#[derive(PartialEq, Eq)]
struct Sale {
    day: String,
    region: String,
    cents: i64,
}

fn sales(text: &str) -> Result<BTreeMap<&str, Sale>, String> {
    let mut rows = BTreeMap::new();
    let mut lines = text.lines();
    if lines.next() != Some("sale_id\tday\tregion\tamount_minor") {
        return Err("invalid sales header".to_owned());
    }
    for line in lines {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, day, region, cents] = fields.as_slice() else {
            return Err(format!("invalid sale: {line}"));
        };
        if id.is_empty() || day.is_empty() || region.is_empty() {
            return Err(format!("missing sale key: {line}"));
        }
        let sale = Sale {
            day: (*day).to_owned(),
            region: (*region).to_owned(),
            cents: cents
                .parse()
                .map_err(|_| format!("invalid amount: {line}"))?,
        };
        if rows.insert(*id, sale).is_some() {
            return Err(format!("duplicate sale {id}"));
        }
    }
    Ok(rows)
}

fn repair(before: &str, after: &str) -> Result<String, String> {
    let before = sales(before)?;
    let after = sales(after)?;
    let mut days = BTreeSet::new();
    let keys: BTreeSet<_> = before.keys().chain(after.keys()).copied().collect();
    for key in keys {
        let old = before.get(key);
        let new = after.get(key);
        if old != new {
            days.extend(old.into_iter().chain(new).map(|sale| sale.day.as_str()));
        }
    }
    let mut totals = BTreeMap::new();
    for sale in after
        .values()
        .filter(|sale| days.contains(sale.day.as_str()))
    {
        let total = totals.entry((&sale.day, &sale.region)).or_insert(0_i64);
        *total = total
            .checked_add(sale.cents)
            .ok_or("total exceeds supported range")?;
    }
    let mut result = vec![format!(
        "replace_days={}",
        days.into_iter().collect::<Vec<_>>().join(",")
    )];
    for ((day, region), amount) in totals {
        result.push(format!("{day}\t{region}\t{amount}"));
    }
    Ok(result.join("\n"))
}

fn main() -> ExitCode {
    let files: Vec<_> = env::args_os().skip(1).collect();
    let [before, after] = files.as_slice() else {
        eprintln!("usage: warehouse-repair-lab <before.tsv> <after.tsv>");
        return ExitCode::from(2);
    };
    let report = fs::read_to_string(before)
        .and_then(|before| fs::read_to_string(after).map(|after| (before, after)))
        .map_err(|error| error.to_string())
        .and_then(|(before, after)| repair(&before, &after));
    match report {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::repair;

    #[test]
    fn moving_a_sale_requires_replacing_the_old_and_new_days() {
        assert_eq!(
            repair(
                include_str!("../fixtures/before.tsv"),
                include_str!("../fixtures/after.tsv")
            )
            .unwrap(),
            include_str!("../fixtures/expected.txt").trim_end()
        );
    }

    #[test]
    fn removing_the_last_sale_still_invalidates_its_day() {
        let header = "sale_id\tday\tregion\tamount_minor\n";
        let before = format!("{header}SALE\t2026-01-01\tWest\t10\n");
        assert_eq!(repair(&before, header).unwrap(), "replace_days=2026-01-01");
    }
}

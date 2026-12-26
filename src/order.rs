use std::collections::{HashMap, HashSet};

// In which order you read a change: who calls something comes before what it calls, and what has to do with each other
// stays together. Never the alphabet

// one piece of code to read. `above`: which ones that you've read by then have to do with it
#[derive(Clone, PartialEq, Debug)]
pub struct Stop { pub tile: usize, pub above: Vec<usize> }

#[derive(Default, PartialEq, Debug)]
pub struct Order {
    pub parts: Vec<Vec<Stop>>, // the biggest first. Nothing leads from one to another
    pub alone: Vec<usize>,     // these have to do with none of the others
    pub round: bool,           // somewhere they call each other in a circle: nobody is first there
}

impl Order {
    pub fn tiles(&self) -> impl Iterator<Item = usize> { self.parts.iter().flatten().map(|s| s.tile).chain(self.alone.iter().copied()) }
}

// `next`: what each one uses, in the order it does. `home`: the type it belongs to. `turned`: what's used comes first
pub fn order(tiles: &[usize], next: impl Fn(usize) -> Vec<usize>, home: impl Fn(usize) -> Option<usize>, turned: bool) -> Order {
    let at: HashMap<usize, usize> = tiles.iter().enumerate().map(|(i, &t)| (t, i)).collect();
    let uses: Vec<Vec<usize>> = tiles.iter().enumerate().map(|(i, &t)| {
        let mut seen = HashSet::from([i]);
        next(t).into_iter().filter_map(|to| at.get(&to).copied()).filter(|&to| seen.insert(to)).collect()
    }).collect();

    // who has to do with whom
    let mut up: Vec<usize> = (0..tiles.len()).collect();
    fn top(up: &mut [usize], mut i: usize) -> usize { while up[i] != i { up[i] = up[up[i]]; i = up[i]; } i }
    let mut homes: HashMap<usize, usize> = HashMap::new();
    for (i, list) in uses.iter().enumerate() {
        let with = home(tiles[i]).map(|h| *homes.entry(h).or_insert(i));
        for &to in list.iter().chain(&with) { let (a, b) = (top(&mut up, i), top(&mut up, to)); up[a.max(b)] = a.min(b); }
    }
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); tiles.len()];
    for i in 0..tiles.len() { groups[top(&mut up, i)].push(i); }
    groups.retain(|g| !g.is_empty());
    groups.sort_by_key(|g| std::cmp::Reverse(g.len())); // the same size: as they are in the files

    let mut used = vec![false; tiles.len()];
    for &to in uses.iter().flatten() { used[to] = true; }
    let mut out = Order::default();
    let mut done = vec![false; tiles.len()];
    for group in groups {
        if let [one] = group[..] { out.alone.push(tiles[one]); continue }
        // As deep as it goes, and write down who's finished: whoever is finished last comes first.
        // Start where nothing leads to. What's left after that only goes in circles
        let starts = group.iter().rev().filter(|&&i| !used[i]).chain(group.iter().filter(|&&i| used[i]));
        let mut list = Vec::new();
        for &start in starts {
            if std::mem::replace(&mut done[start], true) { continue }
            let mut path = vec![(start, uses[start].len())];
            while let Some((i, left)) = path.last_mut() {
                if *left == 0 { list.push(*i); path.pop(); continue }
                *left -= 1;
                let to = uses[*i][*left];
                if !std::mem::replace(&mut done[to], true) { path.push((to, uses[to].len())); }
            }
        }
        list.reverse();
        let place: HashMap<usize, usize> = list.iter().enumerate().map(|(n, &i)| (i, n)).collect();
        out.round |= list.iter().any(|i| uses[*i].iter().any(|to| place[to] < place[i]));
        if turned { list.reverse(); }
        let mut above: HashMap<usize, Vec<usize>> = HashMap::new(); // what's read by then, and has to do with it
        let place: HashMap<usize, usize> = list.iter().enumerate().map(|(n, &i)| (i, n)).collect();
        for &i in &list { for &to in &uses[i] { let (user, thing) = if turned { (to, i) } else { (i, to) }; if place[&user] < place[&thing] { above.entry(thing).or_default().push(tiles[user]); } } }
        out.parts.push(list.into_iter().map(|i| Stop { tile: tiles[i], above: above.remove(&i).unwrap_or_default() }).collect());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(arrows: &[(usize, usize)], tiles: &[usize], turned: bool) -> Order { order(tiles, |t| arrows.iter().filter(|a| a.0 == t).map(|a| a.1).collect(), |t| (t >= 90).then_some(9), turned) }
    fn numbers(order: &Order) -> Vec<Vec<usize>> { order.parts.iter().map(|p| p.iter().map(|s| s.tile).collect()).collect() }

    #[test]
    fn callers_come_first() {
        let arrows = [(3, 1), (3, 2), (1, 0), (2, 0), (7, 6), (5, 5)];
        let all = read(&arrows, &[0, 1, 2, 3, 4, 5, 6, 7], false);
        assert_eq!(numbers(&all), [vec![3, 1, 2, 0], vec![7, 6]]);
        assert_eq!((all.alone.as_slice(), all.round), ([4, 5].as_slice(), false));
        assert_eq!(all.parts[0][3].above, [1, 2]);
        assert_eq!(all.tiles().count(), 8);
        let back = read(&arrows, &[0, 1, 2, 3], true);
        assert_eq!(numbers(&back), [[0, 2, 1, 3]]);
        assert_eq!((back.parts[0][0].above.len(), back.parts[0][3].above.len()), (0, 2));
        // functions of one type stay together, even if none calls the other
        assert_eq!(numbers(&read(&[], &[4, 91, 92], false)), [[91, 92]]);
        assert_eq!(read(&[], &[], false), Order::default());
    }

    #[test]
    fn circles_end() {
        let all = read(&[(1, 2), (2, 3), (3, 1), (0, 1)], &[0, 1, 2, 3], false);
        assert_eq!((numbers(&all), all.round), (vec![vec![0, 1, 2, 3]], true));
        let round = read(&[(1, 2), (2, 1)], &[1, 2], false);
        assert_eq!((round.tiles().count(), round.round), (2, true));
        // very deep: nothing here calls itself
        let deep: Vec<usize> = (0..50_000).collect();
        assert_eq!(order(&deep, |t| vec![t + 1], |_| None, false).parts[0].len(), 50_000);
    }
}

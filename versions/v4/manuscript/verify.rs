// Exact arithmetic for the least prime factor of 4*2^(2^k)+3, k even and >= 2.
// Each tuple is (prime p, first index r, step d), so k = r + d*j.
const ROWS: [(usize, usize, usize); 10] = [
    (67, 2, 10), (271, 16, 36), (523, 22, 84), (1399, 26, 58),
    (1621, 16, 108), (1669, 6, 138), (1759, 274, 292),
    (2203, 94, 366), (2251, 68, 100), (2383, 10, 44)
];

fn prime(p: usize) -> bool {
    (2..).take_while(|d| d*d <= p).all(|d| p % d != 0)
}

fn divisor_rows() {
    let mut rows = Vec::new();
    let (mut primes, mut states) = (0, 0);
    for p in (3..=2383).step_by(2).filter(|&p| prime(p)) {
        primes += 1;
        let mut seen = vec![0; p];
        let mut hits = Vec::new();
        let (mut k, mut x) = (2, 16 % p);
        while seen[x] == 0 {
            seen[x] = k;
            states += 1;
            if (4*x+3) % p == 0 { hits.push(k); }
            let y = x*x % p;
            x = y*y % p;
            k += 2;
        }
        if !hits.is_empty() {
            assert_eq!(seen[x], 2);
            assert_eq!(hits.len(), 1);
            rows.push((p, hits[0], k-2));
        }
    }
    assert_eq!(rows, ROWS);
    assert_eq!((primes, states), (353, 17568));
    println!("{primes} odd primes, {states} distinct pairs (p,x)");
    println!("(prime, first even index, step) = {rows:?}");
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 { (a,b) = (b,a%b); }
    a
}

// Intersect k = u*n+v with every row up to and including the proposed divisor.
fn intersect(u: usize, v: usize, bound: usize, expected: &[(usize,usize,usize)]) {
    let mut classes = Vec::new();
    for (p,r,d) in ROWS {
        if p > bound { break; }
        let period = d / gcd(u,d);
        for n in 0..period {
            if (u*n+v) % d == r { classes.push((p,n,period)); }
        }
    }
    assert_eq!(classes, expected);
    println!("k = {u}n+{v} through {bound}, (prime, residue of n, modulus) = {classes:?}");
}

fn pow2(e: usize, m: usize) -> usize {
    (0..e).fold(1, |x,_| (2*x) % m)
}

// A second calculation uses e = 2^k mod (p-1), together with k mod d.
fn exponent_check() {
    let mut count = 0;
    for p in (3..=2383).step_by(2).filter(|&p| prime(p)) {
        let row = ROWS.iter().find(|&&(q,_,_)| q == p);
        let d = row.map_or(1, |&(_,_,step)| step);
        let mut seen = std::collections::HashSet::new();
        let (mut k, mut e) = (2, 4 % (p-1));
        while seen.insert((e,k%d)) {
            let divides = (pow2(e+2,p)+3)%p == 0;
            assert_eq!(divides, row.is_some_and(|&(_,r,_)| k%d == r));
            e = 4*e % (p-1);
            k += 2;
            count += 1;
        }
    }
    assert_eq!(count, 18843);
    println!("{count} exponent and index states");
}

fn exception(n: usize) -> bool {
    let k = 44*n+10;
    let outside = [(10,2),(36,16),(84,22),(58,26),(138,6)]
        .iter().all(|&(d,r)| k%d != r);
    assert_eq!(outside, n%5!=3 && n%21!=6 && n%29!=3 && n%69!=25);
    let minimum = ROWS.iter().find(|&&(_,r,d)| k%d==r).unwrap().0;
    let fails = outside && minimum < 2383;
    assert_eq!(fails, outside && (n%73==6 || n%183==135));
    fails
}

fn main() {
    divisor_rows();
    exponent_check();
    intersect(44,10,2383,&[(67,3,5),(523,6,21),(1399,3,29),(1669,25,69),
        (1759,6,73),(2203,135,183),(2383,0,1)]);
    intersect(10,2,67,&[(67,0,1)]);
    intersect(36,16,271,&[(67,1,5),(271,0,1)]);
    intersect(84,22,523,&[(67,0,5),(523,0,1)]);
    intersect(58,26,1399,&[(67,2,5),(271,11,18),(523,26,42),(1399,0,1)]);
    intersect(138,6,1669,&[(67,2,5),(1399,22,29),(1669,0,1)]);
    intersect(300,68,2251,&[(1399,19,29),(2251,0,1)]);
    intersect(100,68,2251,&[(271,2,9),(1399,28,29),(1621,20,27),
        (1669,67,69),(2203,143,183),(2251,0,1)]);
    assert_eq!((0..=79).find(|&n| exception(n)),Some(79));
    let left = 5_763_867;
    let ends: Vec<_> = (left..=left+365).filter(|&n| exception(n)).collect();
    assert_eq!(ends, [left, left+365]);
    for d in [5,21,29,69] { assert_eq!(gcd(73,d),1); }
    println!("Consecutive exceptional parameters {ends:?}, gap 365");
    for (p,_,_) in ROWS {
        let mut y = 2;
        for _ in 0..p { y = y*y % p; }
        assert_ne!(y,1);
    }

    let k = 44*79+10;
    assert_eq!(k, 274+292*11);
    assert_eq!([10,36,84,58,138].map(|m| k%m), [6,30,42,6,36]);
    assert_eq!([pow2(292,879),pow2(274,879),pow2(879,1759),pow2(720,1759)],
               [1,718,1,1756]);
    for (n,p) in [(0,2383),(6,523),(79,1759),(135,2203),(6357,1759)] {
        let first = ROWS.iter().find(|&&(_,r,d)| (44*n+10)%d==r).unwrap();
        assert_eq!(first.0,p);
    }

    // Count n modulo lcm(21,69,183). Moduli 5,29,73 are coprime to this lcm.
    let mut good = [0;3];
    let mut second = 0;
    for n in 0..3*7*23*61 {
        if n%21 != 6 && n%69 != 25 {
            good[n%3] += 1;
            if n%183 == 135 { second += 1; }
        }
    }
    assert_eq!(good, [138*61,154*61,161*61]);
    assert_eq!(second, 138);
    let total = good.iter().sum::<usize>();
    let (num,den) = (total+72*second,73*total);
    let g = gcd(num,den);
    assert_eq!((num/g,den/g),(12523,672403));
    println!("a(3486) = 1759, a(5950) = 2203");
    println!("Relative density of exceptions = {}/{}",num/g,den/g);
}

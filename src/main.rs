use std::collections::HashMap;

#[allow(dead_code)]
enum Direction {
    Up,
    Down,
    Left,
    Right,    
}

fn main() {

    // Ceci est un commentaire en une seule ligne
    println!("Bojour, le monde !");
    println!("Bojour, les amis de la data");

    /* Ceci est un commentaire en plusieurs lignes 
       Ceci est un commentaire en plusieurs lignes
       Ceci est un commentaire en plusieurs lignes 
    */

    // Variables et types
    let nom = "Rostaing";
    let age = 10;
    let taille = 1.80;
    let cto = false;
    let autre  = "E";


    println!("Mon nom est : {}", nom);
    println!("Mon âge est : {} ans", age);
    println!("Ma taille est : {}", taille);
    println!("Est-ce que je suis CTO : {} ?", cto);
    println!("Autre: {}", autre);

    // Constantes

    const ANNEE_EN_COURS: i32 = 2025;
    const LETTRE: &str = "E";
    const TAILLE: f64 = 1.85;

    println!("L'année en cours : {}", ANNEE_EN_COURS);
    println!("L'année en cours : {}", LETTRE);
    println!("L'année en cours : {}", TAILLE);

    print!("\n");

    // Opérateurs arithmétiques
    let nombre1 =  5;
    let nombre2 = 2;

    // La somme de deux entiers (+)
    let somme = nombre1 + nombre2;

    println!("{} + {} = {}", nombre1, nombre2, somme);

    // La soustraction de deux entiers (-)
    let soustraction = nombre1 - nombre2;

    println!("{} - {} = {}", nombre1, nombre2, soustraction);

    // La multiplication de deux entiers (*)
    let multiplication = nombre1 * nombre2;

    println!("{} x {} = {}", nombre1, nombre2, multiplication);

    // La division de deux entiers (/)
    let division = nombre1 / nombre2;

    println!("{} / {} = {}", nombre1, nombre2, division);

    // Le modulo de deux entiers (%)
    let modulo = nombre1 % nombre2;

    println!("{} % {} = {}", nombre1, nombre2, modulo);

    print!("\n");

    // Opérateurs d'affectation
    let mut x = 5;
    println!("Etape 1: {}", x);
    x += 3; // x = x + 3
    println!("Etape 2: {}", x);
    x =  x + 2;
    println!("Etape 3: {}", x);

    print!("\n");

    println!("Etape 1: {}", x);
    x -= 3; // x = x + 3
    println!("Etape 2: {}", x);
    x =  x - 2;
    println!("Etape 3: {}", x);

    print!("\n");
    
    println!("Etape 1: {}", x);
    x *= 3; // x = x + 3
    println!("Etape 2: {}", x);
    x =  x * 2;
    println!("Etape 3: {}", x);

    print!("\n");
    
    println!("Etape 1: {}", x);
    x /= 3; // x = x + 3
    println!("Etape 2: {}", x);
    x =  x / 2;
    println!("Etape 3: {}", x);

    print!("\n");
    
    println!("Etape 1: {}", x);
    x %= 3; // x = x + 3
    println!("Etape 2: {}", x);
    x =  x % 2;
    println!("Etape 3: {}", x);

    print!("\n");
    // Opérateurs de comparaison

    /*
        5 == 5 ---> true (égal: ==)
        5 != 3 ---> true (différence: !=)
        7 > 3  ---> true (>)
        8 < 5  ---> false (<)
        3 >= 2 ---> true (>=)
        4 <= 0 ---> false (<=)
    
     */

    let a = 4;
    let b = 0;

    print!("{} <= {}: {}",a, b, a <= b);

    print!("\n");
    // Opérateurs logiques

    /*
        && --- > AND
        || ---> OR
        !  ---> NOT
    
     */

    let logged_in = true;
    let is_admin = false;

    println!("C'est user courant: {}", logged_in && !is_admin);
    println!("C'est user courant: {}", logged_in || is_admin);
    println!("User connecté : {}", logged_in);
    println!("Pas connecté : {}", !logged_in);

    print!("\n");
    // Structures conditionnelles (if..else)

    if 10 > 5 {
        println!("Vrai");
    }


    if 1 > 2 {
        println!("Vrai");
    } else {
        println!("Faux");
    }

    let n1 = 3;
    let n2 = 5;

    if n1 > n2 {
        println!("Vrai, {} est supéreiur à {}", n1, n2);
    } else {
        println!("Faux, {} n'est pas supéreiur à {}", n1, n2);
    }


    let user_age = 18;

    if user_age >= 18 {
        println!("Vous pouvez voter.");
    } else {
        println!("Vous n'avez pas le droit de voter.")
    }


    let time = 20;

    let greeting = if time < 18 {"Good day."} else {"Good evening."};
    println!("{}", greeting);


    if 4 == 0 {
        println!("Vrai");
    } else if 4 != 0 {
        println!("Vrai");
    } else {
        println!("Impossible")
    }


    print!("\n");
    //  Choix (match)

    let jours = 8;

    let resultat = match jours {
        1 => "Lundi",
        2 => "Mardi",
        3 => "Mercredi",
        4 => "Jeudi",
        5 => "Vendredi",
        6 => "Samedi",
        7 => "Dimanche",
        _ => "Ce jour n'existe.",
    };

    println!("{}", resultat);

    print!("\n");

    let day = 1;

    match day {
        1 | 2 | 3 | 4 | 5 => println!("Weekday"),
        6 | 7 => println!("Weekend"),
        _ => println!("Ce jour n'existe pas"),
    };

     print!("\n");
    // Boucles
    // Loop

    // loop {
    //     println!("Jusqu'à.......")
    // }

    let  mut count = 1;

    loop {
        println!("Salut, les amis de la data !");

        if count == 3{
            break;
        }

        count += 1;
    }

    print!("\n");
    // While (Tant que)

    let tab = 2;
    let mut i = 0;

    while i <= 12 {

        println!("{} x {} = {}", tab, i, tab * i);
        
        i += 1;
    }

    print!("\n");
    // For (Pour)
    
    for j in 1..6 {
        println!("j est : {}", j);
    }

    print!("\n");

     for j in 1..=6 {
        println!("j est : {}", j);
    }

    print!("\n");

    for k in 1..=10 {
        if k == 3 {
            continue; // saute 3
        }
        if  k == 5 {
            break; //  arrête
        }

        println!("k est : {}", k);
    }

    print!("\n");
    //  Fonctions

    /* fn nom_fonction() {
        // instructions de codes
    } */

   fn dire_bonjour() {
        println!("Bonjour, le monde !");
   }

   dire_bonjour();

   print!("\n");
   fn salutation(nom: &str) {
        println!("Salut, {} !", nom);
   }

   salutation("Rostaing");


   fn s(x1: i32, x2: i32) -> i32 {
        return x1 + x2;
   }

   let so = s(3, 5);
   println!("La somme est : {}", so);
   
   print!("\n");
   // Propriété

   let w =  String::from("Bonjour");
   let z = w;

   println!("{}", z);

   print!("\n");

   let t = 5;
   let m = t;

    println!("{}", m);

    print!("\n");
    
    let e =  String::from("Salut, Rostaing AI !");
    let h = e.clone();

    println!("{}", h);

    print!("\n");
    // Référence

    let o = String::from("Rostaing AI");
    let r =  &o;

    println!("{}", r);

    print!("\n");

    let l =  2025;
    let d = &l;
    println!("{}", d);


   // Structures de données
    /*
        1. Array
        2. Vector (Vec)
        3. Tuple
        4. HashMap
        5. Structs
        6. Enums
    */

    print!("\n");
    // 1. Array

    let fruits = ["apple", "banana", "orange"];
    let nombres = [5, 40, 80, 100, 90, 30];
    println!("{}", fruits[2]);
    println!("{}", nombres[2]);

    print!("\n");    
    // 2. Vector (Vec)
    
    let mut ft = vec!["apple", "banana", "orange"];
    ft.push("Mango");

    println!("{}", ft[3]);

   print!("\n"); 
   // 3. Tuple

   let personne = ("Rostaing", 8, true);

   println!("{}", personne.2);

    print!("\n");
   // 4. HashMap

   let mut capital_cities = HashMap::new();
   capital_cities.insert("France", "Paris");
   capital_cities.insert("Congo", "Brazzaville");

   println!("La capitale de la République du Congo est: {}", capital_cities["Congo"]);

   print!("\n");
   // 5. Structs

   struct Person {
    nom : String,
    age_per: u32,
    peut_voter: bool,
   }

   let user = Person {
    nom: String::from("Rostaing"),
    age_per: 32,
    peut_voter: true,
   };

   println!("Nom: {}", user.nom);
   println!("Age: {}", user.age_per);
   println!("Peut voter ? {}", user.peut_voter);


   print!("\n");
   // 6. Enums (Enumérations)

   let my_direction = Direction::Down;
   
   match my_direction {
       Direction::Up => println!("Going Up"),
       Direction::Down => println!("Going down"),
       Direction::Left => println!("Going left"),
       Direction::Right => println!("Going right"),
   }


}



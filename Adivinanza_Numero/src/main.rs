/* 

Espacio de comentarios
    Para usar librerias la forma es "use std::libreria"
                                    "use" = usar
                                    "std" = standar = estandar, ya que la libreria que llamamos es una libreria estandar
                                    "::libreria" hace referencia a la libreria en si
        Ejemplo de uso: use std::io; *Siempre se termina cualquier algoritmo con ";"
    Para usar funciones que son bloques de codigo, se utiliza "fn nombre_funcion(parametros) {contenido}"
                                                                "fn" = funcion
                                                                "parametros" = los datos que tomamos de entrada para devolver una salida
        Ejemplo de uso: fn main(){} , funcion main sin parametros
    Para imprimir una cadena de caracteres en pantalla, se usa "println!("CONTENIDO")"
                                                                "println!" = print line = imprimir linea
        Ejemplo de uso: println!("hello world");
    Para almacenar valores con variables o constantes es: Variables: let mut variable = 1 ; Constantes let constante = 1
                                                                    "let" crea la variable/constante
                                                                    "mut" indica si es una variable o constante, mut significa mutable, es decir que se puede cambiar
                                                                    En Rust no existe como tal el termino constante, solo Variable inmutable y variable mutable , referencia a que puede o no cambiar su valor a lo largo de la ejecucion del programa.
        Ejemplo de uso: let mut guess = String::new(); Crea una variable mutable que esta ligada a una nueva instancia de string que esta vacia.
    En el ejemplo anterior usamos "string::new()" llama a una nueva istancia de string (cadena de caracteres)
        el tipo string es proporcionado por la libreria estandar (standard library) que es incremental (puede crecer)
    La syntaxis "::new" indica que "new" (nuevo) esta asociado a una funcion del tipo string (cadena de caracteres)
    En este caso, el ejemplo crea una nueva instancia de string que esta vacia

    Para recibir entradas del usuario, utilizamos "use std::io;" que es la libreria a ocupar
        luego de ello llamamos a la funcion stdin (std = standar = estandar ; in = input = entrada ; significado: Entrada estandar)
        Ejemplo de uso: io::stdin()
                            .read_line(&mut guess)
        En el caso de que no hayamos importado la libreria io, podemos usar la funcion como: std::io::stdin
        En el ejemplo anterior, ".read_line(&mut guess)" llama a "read_line" (leer linea) que agarra lo que ingrese el usuario y lo transforma a string
            por si sola, no sobreescribe el contenido, por eso pasamos una string como argumento que necesita ser mutable para que el metodo cambie el contenido de la string
            Tambien, "&" indica que ese argumento es una referencia, lo que permite dar a multiple parte de tu codigo acceso a un dato sin necesidad de copiarlo en tu memoria multiples veces
    
    Para manejar errores en el algoritmo, usamos ".expect" 
        para entender como usamos eso, entenderemos primero "Result" (resultado), cuando el usuario ingresa un valor en ".read_line" aparte de la string, nos devuelve un valor Result
        Result es una enumeracion, o tambien llamada enum, que es un tipo de dato que puede tener multiples estados posibles, llamamos a posible estado "variantes"
        Las variantes de Result son "Ok" y "Err", lo podemos interpretar como "Todo bien" y "Todo mal"
            de esa forma "Ok" que todo fue un exito y "Err" que la operacion fallo, contiene informacion de como o por que fallo

            Los valores del tipo Result tiene metodos definidos en ellos
                basicamente si el resultado es un "Err" , expect va a detener el programa y mostrar por pantalla lo que pusiste
                si read_line devuelve un "Err" debe ser un error del sistema operativo subyacente
                si expect devuelve un "Ok" simplemente 
            Si no usas expect, el programa compilara pero mandara una advertencia respecto a que no se contempla el manejo de errores con expect.
                En este caso si no usaramos expect en .read_line, Rust indicara que no se manejo una variante de Result de .read_line
    Para imprimir valores de Variables o Constantes por pantalla, se utiliza: println!("Mensaje:{valor}");
                                                                            "Mensaje" es el mensaje comun
                                                                            ":" para separar (no es necesario)
                                                                            {valor}, dentro de {} se almacena el valor a mostrar por pantalla
    Otra forma de usarlo es:
        let x = 5;
        let y = 10;
        println("x = {x} and y + 2 = {}",y + 2); Devuelve: x = 5 and y + 2 = 12.
        La "," despues de "" se usa para separar e indicar que valor queremos mostrar
    
    Como sabemos, el proyecto esta en una binary crate (caja binaria) que es un ejecutable, luego usaremos rand crate que es una caja libreria
        una caja es una coleccion de recursos de codigo de Rust
        Para usar una caja libreria (como rand crate), tenemos que usarla como dependencia, es decir modificar el Cargo.toml y agregarla despues de la seccion [dependencies]
            Cargo.toml
                [dependencies]
                rand = "0.10.1"
        Basicamente indicamos que usaremos cajas externas en nuestro proyecto, especificamos la version
        Cuando incluimos una dependencia externa, Cargo obtiene las últimas versiones de todo lo que la dependencia necesita del registro
            que es una copia de los datos de Crates.io. 
            
            Crates.io es donde la gente en el ecosistema de Rust publica sus proyectos de Rust de código abierto para que otros los usen
                despues de actualizar el registro, Cargo revisa las dependencias ([dependencies]) y descarga cualquier crate listada que no estuviera descargada
            Otra cosa interesante, es que para asegurarse que puedas reconstruir tu codigo cada vez, cargo usara unicamente las versiones especificadas de las dependencias
                Es un mecanismo que se guarda la primera vez que compilas tu codigo, llamado "Cargo.lock" cuando reconstruyes tu proyecto en el futuro, cargo usa ese documento para construirlo tal como deberia ser
        Si quieres actualizar una Crate , cargo te permite usar "cargo update", que ignora "Cargo.lock" y actualiza a la ultima version de la Crate que hayas especificado en "Cargo.toml"
        Es importante recordar que el lugar donde tengas tu codigo debe llamarse main.rs o de lo contrario no se podra actualizar

        "use rand::prelude::*" permite que nuestro programa use los items de la caja rand (rand crate)
        "rand::rng" es una funcion que nos da un numero aleatorio que usaremos
        "random_range" es un metodo para el generador de numero aleatorio (el anteriormente mencionado)
            Este metodo esta definido con RngExt que es un atributo parte del modulo "rand::prelude"
            El metodo toma una expresion de rango como argumento y genera un numero aleatorio en base a ese rango
                inicio..=final  

        Para manejar distintos tipos de valores que ingrese el usuario y compararlos con el numero a adivinar
            usaremos "std::cmp::Ordering" 
            use std::cmp::Ordering 
                std = estandar
                cmp = compare = comparar
                ordering = ordenar 
        El tipo "ordering" es otro enum que tiene las variantes Less, Greater y Equal. Son los 3 tipos de salidas cuando comparas 2 numeros
            usamos la exprecion "match" para tomar decisiones en base a que variante de Ordering tenemos presente cuando se compara

        El programa no puede comparar un string con un numero, ya que son distintos tipos de datos.
            string = cadena de CARACTERES
            numero = puede ser i32 (numero de 32 bit) , u32 (unsigned 32 bit number), i64 (numero de 64 bits)
        
        Una expresión "match" está compuesta por "arms". Un "arm" consiste en un patrón contra el que coincidir, 
        y el código que se debe ejecutar si el valor dado para que coincida se ajusta al patrón de ese "arm".
            Rust toma el valor dado para que coincida y mira a través del patrón de cada "arm" a su vez. 
            Los patrones y la construcción de "match" son poderosas características de Rust
                te permiten expresar una variedad de situaciones que tu código podría encontrar

        Un ejemplo: comparar 50 con 38, el metodo "cmp" va a retornar "Ordering::Greater" porque 50 es mayor que 38
        La expresion "match" va a conseguir el valor "Ordering::Greater" y va a revisar cada patron de "arm"
            "Ordering::Less" no coincide con "Ordering::Greater" entonces ignora ese "arm"
            "Ordering::Greater" si coincide y entonces ejecuta el codigo asociado a "Ordering::Greater"
                como resultado imprime por pantalla "Too big!"

        Continuando con la comparacion y porque no funciona comparar una string con un int (una cadena de caracteres con un numero entero)
            La solucion a esa problematica es convertir esa string a un numero (se recibe 38 como string y lo transformamos a numero u32)
            "let guess: u32 = guess.trim().parse().expect("Please type a number!")"
        Creamos una variable tipo inmutable llamada guess (let guess) 
            usa el mismo nombre que la variable anterior, porque rust nos permite sombrear el valor previo de guess
            sombrear significa reutilizar el nombre de la variable para forzar a crear 2 variables unicas
                guess_str y guess
        Unimos esta nueva variable con la expresion "guess.trim().parse()"
            "guess" en esa expresion hace referencia a la guess anteriormente utilizada que contiene una string
            "trim" es un metodo que elimina de la instancia String cualquier espacio en blanco del inicio y del final
                es necesario realizar "trim" para convertirlo a u32
            "parse" es un metodo que convierte una string a otro tipo de dato, aqui lo usamos para convertirlo a un numero u32
                Necesitamos decirle a Rust el tipo de numero exacto al que queremos convertir, usando "let guess : u32"
                    ":" despues de "guess" le dice a Rust que nosotros vamos a anotar ese tipo de variable
                Solo funcionara si los caracteres pueden ser logicamente convertidos a numeros, si dice "cinco" no funcionaria
        Como mencione anteriormente, los metodos devuelven un tipo de Resultado
            Si el metodo "parse" devuelve un Err , entonces usaremos "expect" para detener la ejecucion del programa y mostrar un mensaje
            Si devuelve un Ok, entonces significa que se pudo convertir a un numero y "expect" va a retornar el valor del numero
    Para permitir multiples adivinanzas, usaremos un Bucle
        La palabra "loop" crea un bucle infinito, lo usaremos para darle al usuario varias oportunidades
            usamos: loop {} , dentro de los corchetes {} se ira repitiendo todo de forma indefinida
        El problema con un bucle es infinito es que el programa nunca va a terminar
            hay 2 ocasiones donde el programa termina: cuando ingresa algo que no es un numero/no puede ser transformado y cuando adivina correctamente
            Anteriormente vimos "Ordering::Less","Ordering::Greater" y tambien tenemos "Ordering::Equal"
                Suponiendo que el usuario ingresa el numero adivinado, entraria en "Ordering::Equal"
            Con esa condicion, el usuario adivino, por ende tiene que terminar el programa
        Usaremos "break" para terminar el programa cuando se adivine
    Para manejar el ingreso de cualquier otra cosa que no sea convertible a numero
        utilizaremos "match" en vez de "expect"
        "let guess: u32 = match guess.trim().parse()"
            como sabemos parse devuelve resultados: Ok y Err
            con match manejamos esos resultados:
                Ok(num) => num,
                Err(_) => continue,
            "_" es una forma de agarrar cualquier valor no importa que tipo de infomracion sea
            "continue" significa que el programa va a seguir a la siguiente instancia del bucle, va a repetirse

De esa forma armamos un juego de adivinanzas


*/

// AMBIENTE 
use std::cmp::Ordering; // 1. Libreria para Comparar
use std::io; // 2. Libreria Input/Output

use rand::prelude::*; // Modulo que contiene las partes mas comunmente usadas de la caja rand

// PROCESO
fn main() { // 3. Funcion Main
    println!("Guess the number!"); //Imprime por pantalla

    let secret_number = rand::rng().random_range(1..=100); //crea una constante, que toma un valor
                                                           //de 1 a 100                            

    loop {  //Bucle que repite lo siguiente:
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line"); //4. Manejo de errores potenciales con Result

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}

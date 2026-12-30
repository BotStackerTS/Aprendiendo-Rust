/*
    Variables y Mutabilidad
        Por defecto las variables son inmutables (se tratan como constantes, 
        pero veremos mas adelante por que no se llaman constantes realmente,
        es decir no cambian su valor a lo largo de la ejecucion del sistema)
        
        Si crearas un programa en rust basico y compilas lo siguiente:
            fn main() {
                let x = 5;
                println!("The value of x is: {x}");
                x = 6;
                println!("The value of x is: {x}");
            }
        Al compilarlo saldra un error de "cannot assing twice to inmutable variable 'x'"
            No se puede asignar 2 veces un valor a una variable INMUTABLE

        En cambio si cambiamos "let x" por "let mut x" y compilamos:
            fn main() {
                let mut x = 5;
                println!("The value of x is: {x}");
                x = 6;
                println!("The value of x is: {x}");
            }
        Esta vez no nos saldra ningun tipo de error ya que como vimos agregamos MUT 
            mut = mutabilidad = puede cambiar de valor a lo largo de la ejecucion del programa

    CONSTANTES
        Declarando constantes: Son parecidas a las variables inmutables pero este tipo de dato
            no puede cambiar, ni usando "mut"
        Se define: const NUMERO_CERO = 0
            "const" = constante 
        Por conveniencia, en Rust se utilizan mayusculas y guiones bajos para los nombres de constantes

    SHADOWING
        Es basicamente ensombrecer variables
        Puedes declarar una nueva variable con el mismo nombre que la variable previa
            haciendo que esta utlima quede "en la sombra" de la nueva variable
        ¿Como se puede entender esto de otra forma?
            Creas: let x = 10;
            Modificas: let  x = 15;
        El compilador de Rust unicamente va a leer 15
        Tomemos en cuenta el concepto de "foco" o "scope", utilizando {} (corchetes) puedes colocar un foco a una parte del programa
            Ejemplo:
            fn main() {
                let x = 5;

                let x = x + 1;

                {
                    let x = x * 2;
                    println!("The value of x in the inner scope is: {x}");
                }

                println!("The value of x is: {x}");
            }
            "x" toma valor 5, luego x+1=6 ; dentro del "foco" {} se le coloca valor 12
            Entonces imrpime 12 luego 6 (pruebalo)

            Es distinto de usar mut, ya que si colocamos let x = 2; luego let mut x = 3; el compilador nos suelta error
                Usando "let" podemos realizar unas cuantas transformaciones en un valor
                    pero la variable tiene que ser inmutable despues de esas transformaciones
            La otra diferencia es que creamos una nueva variable con el mismo nombre
                Supongamos lo siguiente, queremos el numero de espacios vacios:
                    let spaces = "   ";
                    let spaces = spaces.len();
                Podremos conseguir cuanto es la longitud de ese espacio vacio
            "shadowing" nos evita tener que buscar nombres

    Tipos de Datos:
        Cada valor en Rust es un tipo de dato, que dice al compilador
            de que dato esta siendo espicificado para saber como trabajar con eso.
        Tener en cuenta que Rust necesita saber que tipo de variables estamos usando
            el compilador usualmente puede inferir que tipo de datos queremos
                en base al valor y como lo usamos
        En casos donde usamos muchos tipos de datos, tales como convertir una string a numero
            usando "parse". Añadimos notaciones como:
                let guess: u32 = "42".parse().expect("Not a number!");
            Sin "u32" Rust muestra un error, ya que necesita mas informacion para determinar
                el tipo de dato que estamos usando.

        Tipos Escalares:
            "scalar type" representa un solo valor, Rust tiene 4 valores escalares primarios
                integers = enteros ej: 23
                floating-point numbers = numeros con coma ej: 32,32
                Booleans = Booleano = VERDADERO O FALSO
                characters = caracteres = letras
        
            Tipos Enteros (Integers)
                Numero sin una componente fraccionaria, inician con "i" usando 32 bits de espacio
                Tambien puede iniciar con "u". ¿Que es "i" o "u"?
                    i = signed = con signo = puede ser positivo o negativo
                    u = unsigned = sin signo = unicamente positivo
                Tamaños en bits: 8, 16, 32 , 64, 128, dependiente de la arquitectura
                i8/u8 ; i16/u16 ; i32/u32 ; i64/u64 ; i128/u128 ; isize/usize

                La cantidad que cada numero puede almacenar es:
                    [−2^(n − 1)] a [2^(n − 1)− 1] para numeros con simbolo
                        ejemplo 8 bits, n=8 representa desde -128 a 127
                    2^n − 1 para numeros sin simbolo
                        ejemplo 8 bits, n=8 representa de 0 a 255
                Los "depende de la arquitectura", cambian de 32 a 64. Cada arquitectura de computadora
                    puede ser de 32 o 64 bits
                
                La representacion puede ser decimal, hexadecimal, octal, binaria y byte
                    Tabla:
                        Numero Literal  Ejemplo
                        Decimal                 98_222
                        Hex	                    0xff
                        Octal	                0o77
                        Binary	                0b1111_0000
                        Byte (u8 unicamente)    b'A'
                
                Puede existir un error de tipo "overflow" o sobreflujo
                    ocurre cuando se especifica un tamaño y se ingresa/asigna un numero mayor a ese tamaño
                    ejemplo: u8 maximo valor 255, y se le asigna 256. Al compilarlo Rust lanza un error
                    si usas --release , no mostrara ese error porque el compilador no controla si hay sobreflujo

            Tipo coma flotante (floating-point)
                Rust tiene 2 primitivas para los numeros con coma
                    Son f32 y f64, 32 bits y 64 bits en tamaño
                    De forma predeterminada el tipo es f64, ya que para las CPU's modernas
                        tiene casi la misma velocidad f32 que f64, pero f64 tiene mayor precision
                

            Tipo Booleano:
                Puede tener 2 valores, verdadero o falso, true y false
   
            Tipo Caracter:
                Compone el alfabeto, es lo mas primitivo
                    ejemplo: let c = 'z'; la variable "c" tiene valor 'z'
                A diferencia de la "string", que precisamente se especifica con "" comillas dobles
                    los caracteres individuales se usan con '' comillas individuales

    Operaciones Numericas
        Rust tiene soporte para las operaciones basicas de matematicas
        adicion,sustraccion,multiplicacion, division y resto

    Tipos Compuestos
        Los "compound types" pueden agrupar multiples valores en un solo tipo
        Rust tiene 2 tipos de compuestos primitivos, tuplas y arreglos (tuples and arrays)

        Tipo Tupla
            Es una forma general de agrupar numerosos valores con una variedad 
                de tipos en un solo tipo compuesto.
            La tupla tiene una longitud determinada, es decir una vez declarada no pueden cambiar
            Para crear una tupla usamos comas separadas, como una lista de valores dentro de parentesis
                Ejemplo: let tup: (i32, f64, u8) = (500, 6.4 , 1);
            Los valores no tienen que ser los mismos
                Opcionalmente agregamos el tipo de notacion de los numeros
            Si llamasemos a la variable, obtendriamos todo
                Si quisieramos un solo valor contenido, usaremos un patron para desconstruir
                    let (x,y,z) = tup;
            Asi si llamamos al valor de "y" obtenemos 6.4
            Otro metodo es usar un periodo o "indice" con el "."
                En el mismo ejemplo, si queremos el valor 500
                    let quinientos = tup.0;
                    let seis_punto_cuatro = tup.1;
            El "." (punto) nos permite seleccionar uno de esos valores, empezando con el indice 0
                El indice 0 seria el primer valor

        El tipo arreglo
            "Array type" es una coleccion de multiples valores, a diferenfcia de la tupla
                los valores contenidos tienen que ser del mismo tipo
            En la tupla vimos que puede contener valores numericos de distinto tipo
            En el arreglo tienen que ser del mismo tipo
            Tambien tiene una longitud determinada que no va a cambiar (en otros lenguajes si cambia)
                let arreglo = [1,2,3,4,5];
            En la tupla usamos (), en los arreglos usamos []
                Los arreglos son utilies cuando quieres localizar datos en una pila
                Tambien si quieres asegurarte que siempre tienes un numero fijo de elementos
            El arreglo no es tan flexible como una variable de tipo vector
            El vector es una coleccion similar, proporcionado por la libreria estandar
                El vector si puede crecer o reducir en tamaño yq que sus contenidos viven en la cola
            Los arreglos son utiles cuando sabes que tienes un numero fijo
            En caso de que no sepas, usa un vector
                let months = ["enero","febrero","marzo"];

            Si quisieras definir un tamaño especfiico (como por ejemplo i32) se define:
                let a: [i32; 5] = [1, 2, 3, 4, 5];
                i32 es el tipo de cada elemento
                5 indica cuantos elementos va a contener

            Para contener 5 elementos con el valor 3, se puede definir de 2 formas
                let a = [3; 5];
                let a = [3, 3, 3, 3, 3];

            Para acceder a un elemento de un arreglo, es parecido a la tupla
                let primero = a[0];
                let segundo = a[1];
            ¿Que pasa si quisieras acceder a una posicion invalida?
                Si tu arreglo tiene 5 elementos y quieres acceder al elemento 9
                Rust lanzara un error de ejecucion ya que es un tipo invalido
                Esto es un ejemplo de la seguridad de memoria en Rust


*/



fn main() {
    println!("Hello, world!");
    let x = 2.0; // f64
    let y: f32 = 3.0; // f32

    let suma = 5 + 10; //adicion
    let diferencia = 95.5 - 4.3; //sustraccion
    let producto = 4 * 30; //multiplicacion
    let cociente = 56.7 / 32.2; //division
    let truncado = -5 / 3; // Resultado: -1
    let resto= 43 % 5; // resto
    let t = true;
    let f: bool = false; //Notacion explicita
    let c = 'z';
    let z: char = 'Z'; // Notacion Explicita
    let heart_eyed_cat = '😻';
}

/*
    Funciones
        Son estructuras frecuentes en Rust, para declararlas
            se utiliza "fn" como vimos anteriormente.
        La funcion main es el punto de entrada de muchos programas
            la estructura de una funcion es sencilla
                fn NOMBRE(parametros){Contenido de la funcion}
        Podemos llamar a una funcion estando en otra funcion
            fn main (){
                otra_funcion();
            }
        Podemos definir la funcion antes o despues de main, Rust no tendra problemas
            Lo unico importante es que tiene que estar dentro del "foco" de la funcion

    Parametros
        Podemos definir las funciones para que tengan parametros
            son variables especiales que son parte de la funcion
        Cuando una funcion tiene parametros, puedes darle un valor en concreto a esos parametros
            Los valores concretos se llaman argumentos
        Un ejemplo aplicado
            fn funcion(x: i32) {
                println!("El valor de x es: {x}")
            }
            fn main() {
                funcion(5);
            }
        Cuando creamos funciones con parametros, tenemos que dar el nombre de la variable y el tipo
            que sera contenido, en este caso variable "x", tipo entero "i32".
                ahi especificamos el parametro
        Tambien pueden existir funciones con parametros distintos
            Ejemplo: fn medidas(valor: i32, unidad: char) {
                println:("La medida es: {valor}{unidad}");
            }
                medidas(5,"c");




*/

fn main() {
    println!("Hello, world!");
    
    otra_funcion();
}

fn otra_funcion() {
    println!("Hola, mundo!");
}

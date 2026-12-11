/*
Espacio de Analisis:
1. Datos de entrada (Inputs del usuario)
Estos son los campos mínimos que tu formulario o base de datos debe solicitar:
• Datos biométricos:
    • Peso actual (en kg)
    • Altura (en cm)
    • Edad (en años)
    • Sexo biológico (Masculino / Femenino) — necesario para las ecuaciones metabólicas.
• Actividad y Objetivo:
    • Nivel de actividad diaria fuera del gimnasio (Sedentario, Ligeramente activo, Moderado, Muy activo).
    • Objetivo principal (Perder grasa, Recomposición corporal, Ganar masa muscular).
• Logística y Salud (Filtros de entrenamiento):
    • Días disponibles para entrenar (2, 3, 4 o más).
    • Equipamiento (Gimnasio, Mancuernas en casa, Sin equipo).
    • Lesiones o restricciones articulares (Ej. Lumbar L4-L5, Rodilla, Hombro) — funcionan como etiquetas de exclusión.
• Preferencias alimentarias (Opcional):
    • Horario de inicio y fin de ingesta (para calcular las horas de ayuno y distribuir las comidas).

2. Cálculos nutricionales y metabólicos (Backend / Lógica)
Paso A: Tasa Metabólica Basal (TMB)
La fórmula más estándar y precisa para población general es Mifflin-St Jeor:
• Hombres: TMB = (10 × peso en kg) + (6,25 × altura en cm) - (5 × edad) + 5
• Mujeres: TMB = (10 × peso en kg) + (6,25 × altura en cm) - (5 × edad) - 161

Paso B: Gasto Energético Total Diario (TDEE)
Multiplica la TMB por un factor de actividad física (incluyendo el entrenamiento):
• Sedentario (poco movimiento diario): TMB × 1,2
• Ligeramente activo (1-3 días de ejercicio / caminatas suaves): TMB × 1,375
• Moderadamente activo (3-5 días de ejercicio + 7.000-10.000 pasos): TMB × 1,55

Paso C: Calorías Objetivo (Seguridad y Sostenibilidad)

Aplica un modificador según el objetivo:
• Perder grasa: TDEE × 0,80 (déficit del 20%). Regla de seguridad: nunca bajar de la TMB ni de 1.200 kcal en mujeres / 1.500 kcal en hombres.
• Recomposición corporal: TDEE × 0,90 (déficit ligero del 10%).
• Ganar masa muscular: TDEE × 1,10 (superávit del 10%).

Paso D: Distribución de Macronutrientes

1. Proteínas (prioridad para proteger músculo):
    • Rango: 1,6 a 2,0 g por kg de peso corporal (si hay sobrepeso elevado, calcular sobre el peso ideal o altura en cm menos 100).
    • Calorías de proteína = gramos de proteína × 4.
2. Grasas saludables (soporte hormonal):
    • Rango: 0,8 a 1,0 g por kg de peso corporal.
    • Calorías de grasa = gramos de grasa × 9.
3. Carbohidratos (energía restante):
    • Calorías restantes = Calorías Objetivo - (Calorías de proteína + Calorías de grasa).
    • Gramos de carbohidratos = \(\frac{\text{Calorías restantes}}{4}\).

3. Lógica de entrenamiento y sobrecarga progresiva

Para la parte del gimnasio, más que fórmulas matemáticas, necesitas un motor de reglas y etiquetas (tags):
• Base de datos de ejercicios: Cada ejercicio debe tener atributos en tu base de datos, por ejemplo:json
{
  "nombre": "Sentadilla con barra",
  "patron": "Empuje tren inferior",
  "equipamiento": "Gimnasio",
  "carga_axial": true,
  "estres_lumbar": "Alto",
  "reemplazo_seguro": "Prensa de piernas inclinada"
}
Usa el código con precaución.
• Algoritmo de filtrado: Si el usuario selecciona "Lesión Lumbar", el sistema filtra todos los ejercicios con "estres_lumbar": "Alto" o "carga_axial": true y los sustituye automáticamente por su "reemplazo_seguro".
• Cálculo de sobrecarga progresiva (Doble progresión):
    • Si en la sesión anterior el usuario completó el máximo de repeticiones objetivo en todas las series (ej. 3 series de 12 reps con 20 kg), la app sugiere automáticamente: Nuevo peso = Peso anterior * 1.05 (redondeado al múltiplo de disco/mancuerna más cercano, usualmente 2 o 2,5 kg) y reinicia el objetivo a 8 repeticiones.

4. Módulo de Ayuno (Opcional)

• Cálculo de ventana: Horas de ayuno = 24 - (Hora última comida - Hora primera comida).
• Distribución de macros: Divide las calorías y proteínas totales entre la cantidad de comidas que entren cómodamente en la ventana de alimentación (ej. si la ventana es de 6 a 8 horas, dividir en 2 comidas grandes + 1 colación proteica).
Si quieres avanzar con el desarrollo, dime qué te resultaría más útil ahora:
Un esquema de base de datos (JSON o tablas SQL) para estructurar los ejercicios y usuarios.Un ejemplo de código (JavaScript o Python) con todas estas fórmulas listas para integrar.Diseñar un prototipo interactivo aquí mismo para probar cómo funcionarían los cálculos.

*/
use std::io;
use std::io::prelude::*;

fn main() {
    println!("Metodo Intelfit");
    println!("Ingrese los siguientes Datos:");
    println!("Peso Actual en KG (unicamente ingrese numeros con decimales ejemplo: 68,23)");
    let mut peso_actual = string::new();
}

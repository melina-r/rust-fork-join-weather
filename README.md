# Informe 
- Retamozo Melina
- Padrón 110065
____

## Introducción

El objetivo de este trabajo práctico es explorar la técnica de programación concurrente Fork-Join para el procesamiento de grandes vólumenes de datos. 

Para esto, se investigaron distintos datasets en Kaggle y finalmente se seleccionó el dataset ["Weather Dataset (US)"](https://www.kaggle.com/datasets/nachiketkamod/weather-dataset-us
) que contiene observaciones meteorológicas diarias de distintas estaciones en los Estados Unidos. El mismo tiene un tamaño de 8.37GB y es de tipo estructurado, con datos separados por comas.

Los campos que contiene son:
- **ID**: Código de identificación de la estación que identifica de forma única cada estación meteorológica.
- **DATE**: Fecha del registro en formato MM-DD-AAAA.
- **TMAX**: Temperatura máxima medida en décimas de grados Celsius.
- **TMIN**: Temperatura mínima medida en décimas de grados Celsius.
- **EVAP**: Evaporación del agua de un tanque evaporimétrico medida en décimas de milímetros.
- **PRCP**: Precipitación medida en décimas de milímetros.
- **Latitude**: Coordenadas de latitud de la estación meteorológica en grados decimales.
- **Longitude**: Coordenadas de longitud de la estación meteorológica en grados decimales.
- **Elevation**: Altitud de la estación meteorológica medida en metros. Los valores que faltan se indican como -999.9.

Para el análisis realizado se seleccionaron las columnas DATE, TMAX, TMIN, PRCP, Latitude y Longitude.

Para las temperaturas y la precipitación, se dividieron los valores por 10 para obtener los valores en grados Celsius y milímetros respectivamente.

Además, para agregar un nivel extra de complejidad a los datos sin sobrecargar demasiado el procesamiento, se dividió arbitrariamente el mapa de Estados Unidos en 4 regiones:
- _Northwest_: lat >= 40 && long < -100
- _Southwest_: lat < 40 && long < -100
- _Northeast_: lat >= 40 && long >= -100
- _Southeast_: lat < 40 && long >= -100

### Transformaciones realizadas

- **Año con mayor acumulación de precipitación por región** \
    Para cada una de las regiones definidas se guardó la precipitación registrada en cada línea del dataset, agrupando por año. Luego, para cada región se seleccionó el año con mayor precipitación acumulada. 
- **Temperatura promedio mensual por región** \
    Para cada una de las regiones definidas se guardó la temperatura máxima y mínima registrada en cada línea del dataset, agrupando por mes. Luego, para cada región y mes se calculó la temperatura promedio como el promedio de las temperaturas máximas y mínimas registradas en ese mes. 

Inicialmente también se consideró realizar una transformación que permita conocer las mayores/menores temperaturas registradas en cualquier momento de la historia para cada estación, pero se descartó para no sobrecargar el procesamiento ya que implicaba guardar las temperaturas de cada estación y aplicar un ordenamiento o búsqueda lineal para cada estación. Tras eliminar esta transformación, el tiempo de procesamiento se redujo considerablemente.

El resultado se guarda en el archivo "results.txt" con el siguiente formato:

```
{
    "monthly_avg_temps": {
        "Northwest": {
            "1": {"avg_tmax": 10.0, "avg_tmin": 0.0},
            "2": {"avg_tmax": 12.0, "avg_tmin": 2.0},
            ...
            "12": {"avg_tmax": 8.0, "avg_tmin": -2.0}
        },
        ...
    },
    "precipitation_accum": {
        "Northwest": {"precipitation": 2000.0, "year": 2019},
        "Southwest": {"precipitation": 1500.0, "year": 2019},
        "Northeast": {"precipitation": 1800.0, "year": 2019},
        "Southeast": {"precipitation": 1700.0, "year": 2019}
    }
}
```
____
## Instrucciones para compilar y ejecutar
1. Descargar el dataset desde [Kaggle](https://www.kaggle.com/datasets/nachiketkamod/weather-dataset-us) y descomprimir el archivo dentro de la carpeta `data` (crear la carpeta si no existe, el path de la misma deberá ser `2025-2c-tp1-melina-r/fork-join/data`).

2. Navegar al directorio del proyecto:
```
cd fork-join
```

3. Ejecutar el siguiente comando para compilar el proyecto:
```
cargo run -- --threads <num_threads>
```
Reemplazando `<num_threads>` por la cantidad de hilos que se desea utilizar.

### Ejemplo de ejecución
```
cargo run -- --threads 4
```
___

## Implementación

### Concurrencia

Para la lectura de los archivos se utilizó la librería Crossbeam, en particular los canales _Multi-producer Multi-consumer_ que son una alternativa a los canales _mpsc_ de rust y prometen tener mejor rendimiento pero sobretodo permiten tener múltiples consumidores. De esta forma, un thread "productor" se encarga de leer los archivos y enviar las líneas leídas a través del canal a varios threads "consumidores" que procesan las líneas recibidas.

Para los threads consumidores se utilizó la librería Rayon con la función `par_bridge` para convertir el receptor del canal en un iterador paralelo. De esta forma, cada thread puede procesar las líneas recibidas de forma concurrente.

El procesamiento como tal de cada línea se realiza en la función `process_line`, que recibe una línea del archivo y actualiza las estructuras de datos compartidas para almacenar los resultados parciales.

Luego, los resultados parciales de cada thread se combinan mediante la función `merge_records`, que recibe los resultados parciales de cada thread y los combina en una única estructura de datos final.

### Procesamiento de los datos

Para el parseo de los datos inicialmente se consideró utilizar la librería `csv` de Rust, sin embargo, al probarla con un archivo de 1.2MB el tiempo de procesamiento era considerablemente mayor que al realizar el parseo manualmente. Por este motivo se optó por implementar el parseo manualmente, leyendo línea por línea y separando los campos con la función `split` de Rust.

Para gestionar los datos a almacenar para cada transformación se implementatron las siguientes estructuras:
- `Region`: Enum que representa las 4 regiones definidas arbitrariamente.
- `TemperatureRecord`: Estructura que almacena la suma de las temperaturas máximas y mínimas y la cantidad de registros para calcular el promedio.
- `WeatherData`: Estructura que almacena los datos necesarios para cada transformación, incluyendo los HashMap para la temperatura promedio mensual y la precipitación acumulada por año y región.

___

## Análisis de performance

Para referencia, el programa fue ejecutado en una máquina con las siguientes características:
- Procesador: Ryzen 5 5600GT (6 núcleos, 12 hilos)
- Memoria RAM: 16GB
- Sistema operativo: Ubuntu 24.04 LTS

Para explorar el impacto de la concurrencia se realizaron pruebas con distintas cantidades de threads: 1, 2, 4, 8, 12 y 16. Al contar con 12 hilos físicos, se esperaba que el tiempo de ejecución disminuyera hasta esa cantidad y luego se mantuviera estable o aumentara ligeramente debido a la sobrecarga de gestión de hilos.

### Tiempos de ejecución

Para medir los tiempos de ejecución se utilizó la librería `time` de Rust, midiendo el tiempo total desde el inicio hasta el final del procesamiento. Para no influir en los resultados, se descartaron los tiempos de compilación y carga inicial del programa. 

| Cantidad de threads | Tiempo total (segundos) |
|---------------------|-------------------------|
| 1                   | 273.683353161s          |
| 2                   | 198.822199151s          |
| 4                   | 192.327841899s          |
| 8                   | 158.962500741s          |
| 12                  | 146.917851978s          |
| 16                  | 149.78427661s           |  

Como se observa en la tabla, el tiempo de ejecución disminuye al aumentar la cantidad de threads hasta 12, que es la cantidad de hilos físicos del procesador. A partir de ahí, el tiempo se mantiene relativamente estable, con una ligera variación que puede atribuirse a la sobrecarga de gestión de hilos y a que no es posible ejecutar más tareas paralelas que los hilos físicos.

### Uso de CPU y memoria

Para tomar las métricas de uso de CPU y memoria se utilizó la herramienta `time` de Linux durante la ejecución del programa.

| Cantidad de threads | Uso de CPU (%) | Uso de memoria máx (kB) |
|---------------------|----------------|-------------------------|
| 1                   | 124            | 4090276                 |
| 2                   | 226            | 9611360                 |
| 4                   | 334            | 2143252                 |
| 8                   | 692            | 621644                  |
| 12                  | 923            | 29540                   |
| 16                  | 943            | 29844                   |  

El uso de CPU crece casi linealmente hasta 4 threads, luego empieza a crecer más lentamente sin llegar a aprovechar al 100% todos los hilos físicos. A pesar de realizar las pruebas sin otros procesos de usuario en ejecución, el sistema operativo y otros procesos de fondo pueden estar utilizando parte de la CPU, lo que limita el uso total disponible para el programa. De todas formas, se observa un buen aprovechamiento de los recursos del sistema.

Algo a destacar es que entre 12 y 16 threads el aumento es casi insignificante debido a los límites físicos del hardware y también a la sobrecarga de gestión de hilos.

Por otro lado, para el uso de la memoria hay un descenso dramático al aumentar la cantidad de threads. Esto se debe a que con más threads, cada uno procesa una porción más pequeña del archivo, lo que reduce la cantidad de datos intermedios almacenados en memoria. Esto es especialmente notable al pasar de 1 a 2 threads, donde el uso de memoria se reduce a menos de la mitad. A partir de ahí, el uso de memoria sigue disminuyendo pero a un ritmo más lento. Sin embargo, es destacable el cambio de 4GB a casi 30MB al pasar de 1 a 12 threads, lo que indica una gestión eficiente de la memoria al dividir el trabajo entre múltiples threads.

___

## Conclusiones

Este trabajo práctico permitió explorar y profundizar en distintos procedimientos de concurrencia en Rust con el fin de encontrar la mejor forma de procesar grandes volúmenes de datos de manera eficiente. Pero sobretodo, permitió explorar y analizar el uso de distintas herramientas del lenguaje que pueden mejorar o empeorar el rendimiento de un programa de acuerdo a su uso.

A través de la experimentación con distintas cantidades de threads, se pudo observar cómo la concurrencia puede mejorar significativamente el rendimiento del procesamiento de datos, reduciendo los tiempos de ejecución y optimizando el uso de recursos del sistema. Sin embargo, también se evidenció que hay configuraciones de threads óptimos para no sobrecargar el sistema con la creación de hilos.


### Posibilidades de mejora

Como futuras mejoras del proyecto, se pueden considerar el agregado de múltiples datasets de ejemplo que proporcionen una visión general del análisis asi como también un análisis en detalle que permita observar a partir de qué cantidad de datos la concurrencia empieza a ser beneficiosa. Del mismo modo, se podría parametrizar la ejecución de cada transformación para permitir al usuario seleccionar cuáles desea ejecutar.

Otro punto interesante sería analizar el uso de distintas estructuras de datos a las propuestas por esta implementación, quizás cambiar los HashMap por otras más eficientes.

Por otro lado, se podría comparar el rendimiento de esta implementación con otras técnicas de concurrencia en Rust, para demostrar que efectivamente la técnica Fork-Join es la más adecuada para este tipo de procesamiento de datos.

Finalmente, como detalle adicional, se podría implementar un sistema de logging para registrar el progreso del procesamiento y facilitar la depuración en caso de errores. También podría agregarse un formateo de salida más amigable para el usuario, con la posibilidad de agregar tiempos de ejecución promedio y estadísticas adicionales sobre el procesamiento.

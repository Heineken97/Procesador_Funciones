import pandas as pd
import matplotlib.pyplot as plt

CSV_FILE = "test_results.csv"

def plot_results(csv_file: str):
    # Leer CSV
    df = pd.read_csv(csv_file)

    # Nos quedamos solo con lo relevante
    df = df[["server", "operation", "concurrency_level", "create_time", "get_time"]]

    # Calculamos tiempo total = create + get
    df["total_time"] = df["create_time"] + df["get_time"]

    # Agrupamos por servidor, operación y concurrencia -> promedio
    grouped = df.groupby(["server", "operation", "concurrency_level"]).mean().reset_index()

    # Graficamos: un gráfico de barras agrupadas
    for op in grouped["operation"].unique():
        plt.figure(figsize=(8,5))
        subset = grouped[grouped["operation"] == op]

        # Pivotamos para tener servidores como columnas
        pivot = subset.pivot(index="concurrency_level", columns="server", values="total_time")

        pivot.plot(kind="bar", width=0.7)
        plt.title(f"Tiempos promedio por concurrencia - Operación: {op}")
        plt.xlabel("Nivel de Concurrencia")
        plt.ylabel("Tiempo promedio (s)")
        plt.xticks(rotation=0)
        plt.legend(title="Servidor")
        plt.grid(axis="y", linestyle="--", alpha=0.7)
        plt.tight_layout()

        # Guardar grafico
        plt.savefig(f"grafico_{op}.png")
        plt.close()
        print(f"[OK] Grafico generado: grafico_{op}.png")

    # También un grafico general de todas las operaciones
    plt.figure(figsize=(10,6))
    pivot_all = grouped.pivot_table(
        index=["operation", "concurrency_level"], 
        columns="server", 
        values="total_time"
    )

    pivot_all.plot(kind="bar", width=0.75)
    plt.title("Tiempos promedio - Todas las operaciones")
    plt.xlabel("Operación y Concurrencia")
    plt.ylabel("Tiempo promedio (s)")
    plt.xticks(rotation=45)
    plt.legend(title="Servidor")
    plt.grid(axis="y", linestyle="--", alpha=0.7)
    plt.tight_layout()
    plt.savefig("grafico_general.png")
    plt.close()
    print("[OK] Grafico general generado: grafico_general.png")

if __name__ == "__main__":
    plot_results(CSV_FILE)

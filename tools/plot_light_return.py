# Draws results/light_return_chart.png from results/light_return.csv 
# Run from the project folder:  python3 tools/plot_light_return.py
import csv
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt

angles, shares = [], []
with open("results/light_return.csv") as f:
    for row in csv.DictReader(f):
        angles.append(float(row["pavilion_deg"]))
        shares.append(float(row["light_out_top"]) * 100)

fig, ax = plt.subplots(figsize=(8, 4.5), dpi=200)
ax.plot(angles, shares, marker="o", linewidth=2.5, color="#2a6fdb")
ax.axvline(40.75, color="#444444", linestyle="--")
ax.text(40.95, 72, "Tolkowsky 40.75°", fontsize=11)
ax.set_xlabel("pavilion angle (degrees)")
ax.set_ylabel("light out the top (%)")
ax.set_ylim(60, 100)
ax.set_title("Diamond (n = 2.417): how much light comes back to the viewer?")
ax.grid(alpha=0.3)
fig.tight_layout()
fig.savefig("results/light_return_chart.png")
print("saved results/light_return_chart.png")

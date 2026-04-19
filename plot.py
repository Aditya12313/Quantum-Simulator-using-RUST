import pandas as pd
import matplotlib.pyplot as plt
import os

# Load CSV
df = pd.read_csv("data/output.csv", dtype={"state": str})

# Use state labels as exported by Rust without any bit-order transforms.
df["state"] = df["state"].astype(str)

# Create folder
os.makedirs("graphs", exist_ok=True)

# Plot
plt.figure()
plt.bar(df["state"], df["count"])

plt.xlabel("State")
plt.ylabel("Counts")
plt.title("Quantum Measurement Results")
plt.xticks(rotation=45)
plt.tight_layout()

plt.savefig("graphs/output.png")
plt.close()

print("Graph saved successfully")
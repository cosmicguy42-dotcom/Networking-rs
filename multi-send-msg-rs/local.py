import subprocess

ip = "127.0.0.1"
port = "8080"

while True:
    msg = input(" ")
    res = subprocess.run(
        ["nc", ip, port],
        input=msg + "\n",
        text=True,
        capture_output=True,
    )
    print(res.stdout, end=" ")

from fastapi import FastAPI
import os

app = FastAPI()

@app.get("/")
def root():
    return {
        "message": "Hello from backend1",
    }


@app.get("/user")
def get_user():
    return {
        "user_id": 1,
        "name": "Poojan",
    }
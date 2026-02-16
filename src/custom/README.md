


il faut une classe qui prend le json et qui fournit les topics
la partie généric


hello -> with struct json
error

```json
[
    {
        "type": "up",
        "payload": "",
        "topic_1": ""
    },
    {
        "type": "mirror",
        "payload": "",
        "topic_1": "", // set
        "topic_2": ""  // get
    }
]
```


type:

- up
- down
- dual_sync (mirror)  set sur url_1, validation sur url_2
- dual_async (command) send command on url_1 and wait for answer on url_2



up
- function: recv
- function: subscribe

down
- function: send

DualSyncClient
- ref on its parent
- topic_1
- topic_2
- topic_error
- payload type
- function: set
- function: get
- function: subscribe

DualAsyncClient
same but with 2 paylaod type
- function: update_value
- function: execute
- function: subscribe




parent trait
- mqtt client
-


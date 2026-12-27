# The ubiquitous language

| Word | What it means |
|---|---|
| Answer | What the client responds to a request of the server. |
| Answer Message | To respond to a request and record a publication. |
| Await Diagnostics | To receive messages until the diagnostics of a document with its marker arrive. |
| Change Class Document | To replace the text of the class document. |
| Child | The process of the server. |
| Class Document | The document of HTML with a line for every class list. |
| Class Document Name | The name of the class document. |
| Class Document Version | The count of the batches the class document received. |
| Close Document | To notify the server that a document is closed. |
| Code Action | The changes the server proposes for a diagnostic. |
| Compose Answer | To return the answer to a request of the server. |
| Compose Class Document Url | To return the address of the class document. |
| Compose Command | To return the command that starts the server. |
| Compose Server Setting | To return the object the server reads as its configuration. |
| Compose Url | To return the address of a path. |
| Compute List Character | To return the character of a class list for one of its line. |
| Compute Offset | To return the offset of a position. |
| Configuration | The module of the configuration of the server. |
| Configuration Method | The method that requests the configuration. |
| Connection | The messages to and from the server. |
| Connection End | The error of a server that closes the connection. |
| Coordinate | The line or the character of a position. |
| Count Servers | To return the count of the servers that share a batch. |
| Diagnose Document | To open a document and return its diagnostics. |
| Diagnostic | A position in a document and a sentence about it, as the server reports it. |
| Diagnostic Provider | The capability of a server that returns diagnostics on request. |
| Distinct Finding | A finding on a distinct list. |
| Distinct List | A class list of a batch without its equal ones. |
| Document Text | The text of a document, whose positions count units of UTF-16. |
| Drain Diagnostics | To remove the publications for a document and return their diagnostics. |
| Edit | The change of a document the server proposes. |
| Exchange Capabilities | To exchange the capabilities of the client and the server. |
| Extension | The end of a file name after its last dot. |
| Extraction Setting | The part of the server setting that states where classes are. |
| First Outcome | The findings of the first session or its error. |
| First Part | The part of the first session. |
| First Session | The server session that opens with the session and inspects every document. |
| Further List | A distinct list outside the first part. |
| Group List Indices | To return the index groups of a batch in the order of their first index. |
| Index Group | The indices of all equal class lists of a batch. |
| Index Map | The indices of a batch by their class list. |
| Initialization | The answer of the server to the first request. |
| Input | The messages from the server. |
| Inspect Distinct Lists | To divide the distinct lists among the servers and return the findings on them. |
| Item | One element of a list the server returns. |
| Line Start | The text before the classes of a line of the class document. |
| List Count | The count of the class lists of a batch. |
| List Index | The index of a class list in its batch. |
| List Indices | The indices of equal class lists in their batch. |
| List Text Edits | To return the edits of the code actions for a diagnostic. |
| Log Method | The name of the method that reports a log message. |
| Marker | The text of the last line of the class document that names its version. |
| Marker Statement | The start of the sentence of the diagnostic for a marker. |
| Matches Marker | Whether a diagnostic is the one for the marker. |
| Maybe Conflict | The conflict of a sentence that names two classes. |
| Maybe Finding | The finding of a diagnostic that is one. |
| Maybe Server Process | The process of the server, where the session started one. |
| Maybe Session | A further server session, where a batch was large enough to start it. |
| Maybe Statement | The sentence of a log message that names an error of the project. |
| Maybe Suggestion | The suggestion of a diagnostic that names a shorter spelling. |
| Maybe Text Edits | The edits of a code action that has some for a document. |
| Message | A request, a response or a notification of the protocol, and the sentence of a diagnostic. |
| Message Receiver | The end of the channel that yields the messages of the server. |
| Message Sender | The end of the channel that receives the messages of the server. |
| Method | The name of a request or a notification. |
| Notification | A message without a response. |
| Open Document | To notify the server that a document is open. |
| Outcome Receiver | The end of the channel that yields the findings of the further servers. |
| Outcome Sender | The end of the channel that receives the findings of a further server. |
| Output Receiver | The end of the channel that yields the messages for the server. |
| Output Sender | The end of the channel that receives the messages for the server. |
| Params | The parameters of a message. |
| Parse List | To return the elements of an answer. |
| Part | The distinct lists one server inspects. |
| Part Index | The index of a part among the parts of a batch. |
| Part Size | The count of the class lists of a part. |
| Part Start | The index of the first class list of a part. |
| Precedence | Whether a character comes before a position. |
| Processor Count | The count of the processors the program may use. |
| Program | The error of a server that does not start. |
| Project | The error of a server that cannot load the style sheet. |
| Project Error Start | The start of a log message about a project the server cannot load. |
| Publication | The diagnostics the server sends for one document. |
| Publication Method | The method of a publication. |
| Range | The positions a diagnostic or an edit covers. |
| Receive Message | To return the next message of the server. |
| Request Count | The count of the requests to the server. |
| Request Identifier | The identifier that joins a response to its request. |
| Resolve Root Url | To return the address of the root without symbolic links. |
| Response | A message that answers a request. |
| Reuse Session | To return a further server session and start it where it is absent. |
| Root Url | The address of the root of the source tree. |
| Select Language | To return the language of a file. |
| Send Message | To write a message to the server. |
| Send Notification | To send a notification. |
| Server Configuration | What starts the server and what the server reads as its configuration. |
| Server Count | The count of the servers that share a batch. |
| Server Limit | The most servers that share a batch. |
| Server List Count | The count of the class lists that are worth a further server. |
| Server Process | The process of the language server, which ends with its session. |
| Server Session | The exchange of messages with one process of the server. |
| Server Setting | The object the server requests as its configuration. |
| Session Count | The count of the further server sessions. |
| Setting Section | The name of the configuration the server requests. |
| Silence | The error of a server that sends no message within the silence limit. |
| Silence Limit | The longest time the session waits for the next message of the server. |
| Start Position | The first position of a range. |
| Start Session | To start a process of the server and exchange the capabilities. |
| Suggestion Code | The code of the diagnostic for a suggestion. |
| Suggestion Separator | The text before the shorter spelling in a suggestion. |
| Syntax | The error of an answer that is no answer of the protocol. |
| Tailwind Linter Infrastructure Language Server Tailwind | The crate tailwind_linter_infrastructure_language_server_tailwind, the language server of Tailwind CSS as a process. |
| Text Edit | A range of a document and the text that takes over from it. |
| Translate Diagnostic | To return the finding of the application for a diagnostic. |
| Transport | The error of a message that never arrives. |
| Unit Count | The count of the units of UTF-16 before a character. |
| Url | The address of a document or a directory. |

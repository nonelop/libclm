# libclm

A library for working with Chain Language Models (CLMs).

## What is a Chain Language Model (CLM)?

A CLM is a text-generation architecture based on Markov chains.

The model predicts the next token using connections from previous tokens. For example, it can learn that the sequence "Hello" is followed by <Comma>, <Space>, and "World".

The next token is predicted by looking at the weight of the connection from the previous token to each candidate, as well as the weights from other previous tokens.

For example, in the text "Today's weather is", the next token after "is" could in principle be anything. However, because "weather" and "Today's" appeared earlier, the weights from "is" shift toward "good" or "bad" rather than "water" or "money".
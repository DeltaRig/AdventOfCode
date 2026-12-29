# JB writed
#include <stdio.h>
#include <string.h>

int match( char * S ) {

  int lenS = strlen( S );

  int bloco = 1;            // Inicia com bloco de 1 letra repetida
  while ( bloco < lenS ) {  // Vai até toda a string repetida

    int ok = 1;
    int volta = 0;  // Vai procurar repeticoes nos blocos
                    // bloco 1 volta 0 : 0, 1, 2, 3, 4, ...
                    // bloco 2 volta 0 : 0, 2, 4, 6, 8, ...
                    // bloco 2 volta 1 : 1, 3, 5, 7, 9, ...
                    // bloco 3 volta 0 : 0, 3, 6, 9, 12, ...
                    // bloco 3 volta 1 : 1, 4, 7, 10, 13, ...
                    // bloco 3 volta 2 : 2, 5, 8, 11, 14, ...

    while ( volta < bloco ) {
      int index = volta;
      char ch = S[volta];

      while ( index < lenS ) {
        // Se são duas letras e são diferentes, quebrou!!
        if ( ch != '?' && S[index] != '?' && ch != S[index] ) {
          ok = 0;
          break;
        }

        // Se estamos em uma letra, tem que ser ela pra sempre
        if ( S[index] != '?' ) ch = S[index];
        index += bloco;
      }

      if ( ok == 0 ) break;
      volta++;
    }
    if ( ok == 1 ) return bloco;
    bloco++;
  }
}

int main() {
    FILE *file = fopen("inputMy.txt", "r");

    if (file == NULL) {
        perror("Erro ao abrir inputMy.txt");
        return 1;
    }

    char input[1000000];
    int ch;
    int len = 0;

    while ((ch = fgetc(file)) != EOF) {
        if (ch != '\n' && ch != '\r') {
            input[len++] = (char)ch;
        }
    }

    input[len] = '\0';
    fclose(file);

    printf("Total instructions part 2: %d\n", match(input));

    return 0;
}
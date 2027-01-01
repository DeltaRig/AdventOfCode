// Day 4 Advent of Code 2026

#include <stdio.h>
#include <string.h>

int match(char* s){
    int ls = strlen(s);
    int b = 1;
    while((b < ls)){
        int ok=1;
        int v = 0;
        while(v < b){
            int i = v;
            char ch= s[v];

            while(i < ls){
                char cur = s[i];
                // if two know letters are the not same, then it is not a match
                if(cur != ch && cur != '?' && ch != '?'){
                    ok = 0;
                    break;
                }
                // if we find know letter
                if(cur != '?'){
                    ch = cur;
                }
                i += b;
            }
            if(!ok){
                break;
            }
            v++;
        }
        if(ok){
            return b;
        }
        b++;
    }
    return ls;
}

int main() {
    FILE *file = fopen("inputMy.txt", "r");

    if (file == NULL) {
        perror("Erro ao abrir inputMy.txt");
        return 1;
    }

    char input1[1000000];
    char input[1000000];
    int ch;
    int len = 0;
    int lineLen = 0;
    int total1 = 0;
    while ((ch = fgetc(file)) != EOF) {
        if (ch != '\n' && ch != '\r') {
            input[len++] = (char)ch;
            input1[lineLen++] = (char)ch;
        } else if (ch == '\n') {
            input1[lineLen] = '\0';

            if (lineLen > 0) {
                total1 += match(input1);
            }

            lineLen = 0;
        }
        
    }
    // Handle the last line if the file doesn't end with '\n'
    if (lineLen > 0) {
        input1[lineLen] = '\0';
        total1 += match(input1);
    }

    input[len] = '\0';
    fclose(file);

    printf("Total instructions part 1: %d\n", total1);

    // Part 2
    printf("Total instructions part 2: %d\n", match(input));
}